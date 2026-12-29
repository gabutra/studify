#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod agents;
mod export;
mod geo;
mod model;
mod render;
mod ui;

use agents::Api;
use serde::{Deserialize, Serialize};
use slint::{Image, Model as _, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel, Weak};
use std::path::PathBuf;
use std::rc::Rc;
use ui::{App, Card, Msg};
use slint::ComponentHandle;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(Serialize, Deserialize, Default)]
struct Settings {
    url: String,
    model: String,
    key: String,
}

#[derive(Serialize, Deserialize, Default)]
struct SavedMsg {
    user: bool,
    text: String,
    models: Vec<model::Model>,
}

#[derive(Serialize, Deserialize, Default)]
struct Chat {
    title: String,
    /// what the LLM remembers, order blocks and all
    history: Vec<(bool, String)>,
    /// what you see. Pictures aren't stored, we just draw them again
    shown: Vec<SavedMsg>,
}

/// `current == None` is a blank chat: it only exists once you say something.
#[derive(Default)]
struct State {
    chats: Vec<Chat>,
    current: Option<usize>,
    messages: Rc<VecModel<Msg>>,
    titles: Rc<VecModel<slint::SharedString>>,
    /// demo mode keeps its hands off your real chats
    read_only: bool,
}

thread_local! {
    static STATE: std::cell::RefCell<State> = std::cell::RefCell::new(State::default());
}

const SIZE: usize = 480;

fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_else(|| ".".into())).join("Studify")
}

fn output_dir() -> PathBuf {
    std::env::var_os("USERPROFILE").map_or_else(|| ".".into(), PathBuf::from).join("Documents").join("Studify")
}

/// Start numbering after what's already on disk. Nobody likes a vanished dragon.
fn last_saved() -> usize {
    let entries = std::fs::read_dir(output_dir()).into_iter().flatten().flatten();
    entries.filter_map(|e| e.file_name().to_string_lossy().split(' ').next()?.parse().ok()).max().unwrap_or(0)
}

fn save(index: usize, m: &model::Model) -> std::io::Result<()> {
    let file = format!("{index:03} {}", export::safe_name(&m.name));
    let (obj, mtl) = export::obj(&geo::build(m), &format!("{file}.mtl"));
    let dir = output_dir();
    std::fs::create_dir_all(&dir)?;
    std::fs::write(dir.join(format!("{file}.obj")), obj)?;
    std::fs::write(dir.join(format!("{file}.mtl")), mtl)
}

fn draw(m: &model::Model) -> Vec<u8> {
    render::render(&geo::build(m), SIZE)
}

fn card(name: &str, pixels: &[u8]) -> Card {
    let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(pixels, SIZE as u32, SIZE as u32);
    Card { name: export::safe_name(name).into(), preview: Image::from_rgba8(buffer) }
}

fn row(msg: &SavedMsg) -> Msg {
    let cards: Vec<Card> = msg.models.iter().map(|m| card(&m.name, &draw(m))).collect();
    Msg { user: msg.user, text: msg.text.as_str().into(), cards: ModelRc::new(VecModel::from(cards)) }
}

impl State {
    fn chat(&mut self) -> &mut Chat {
        let i = *self.current.get_or_insert_with(|| {
            self.chats.insert(0, Chat::default());
            0
        });
        &mut self.chats[i]
    }

    fn say(&mut self, user: bool, text: &str) -> usize {
        let chat = self.chat();
        if chat.title.is_empty() {
            chat.title = text.chars().take(40).collect();
        }
        let msg = SavedMsg { user, text: text.into(), models: Vec::new() };
        self.messages.push(row(&msg));
        self.chat().shown.push(msg);
        self.messages.row_count() - 1
    }

    fn add_model(&mut self, at: usize, m: model::Model, pixels: &[u8]) {
        if let Some(msg) = self.messages.row_data(at) {
            msg.cards.as_any().downcast_ref::<VecModel<Card>>().unwrap().push(card(&m.name, pixels));
            self.chat().shown[at].models.push(m);
        }
    }

    fn persist(&self, app: &App) {
        self.titles.set_vec(self.chats.iter().map(|c| c.title.as_str().into()).collect::<Vec<_>>());
        app.set_current_chat(self.current.map_or(-1, |i| i as i32));
        if !self.read_only {
            let dir = data_dir();
            let _ = std::fs::create_dir_all(&dir)
                .and_then(|_| std::fs::write(dir.join("chats.json"), serde_json::to_string(&self.chats).unwrap_or_default()));
        }
    }

    fn open(&mut self, chat: Option<usize>, app: &App) {
        self.current = chat;
        let rows: Vec<Msg> = chat.map(|i| self.chats[i].shown.iter().map(row).collect()).unwrap_or_default();
        self.messages.set_vec(rows);
        app.set_viewing_msg(-1);
        app.set_busy(false);
        app.set_status("".into());
        self.persist(app);
    }
}

/// Back to the UI thread. If you hit Stop or left the chat, the news is dropped.
fn on_ui(app: &Weak<App>, stop: &Arc<AtomicBool>, f: impl FnOnce(&App, &mut State) + Send + 'static) {
    let (app, stop) = (app.clone(), stop.clone());
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(app) = app.upgrade() {
            if !stop.load(Ordering::Relaxed) {
                STATE.with_borrow_mut(|s| f(&app, s));
            }
        }
    });
}

fn work(app: Weak<App>, api: Api, history: Vec<(bool, String)>, stop: Arc<AtomicBool>, saved: Arc<AtomicUsize>) {
    let finish = |app: &App, s: &mut State| {
        app.set_busy(false);
        app.set_status("".into());
        s.persist(app);
    };
    let reply = match agents::talk(&api, &history) {
        Ok(r) => r,
        Err(e) => {
            return on_ui(&app, &stop, move |app, s| {
                s.say(false, &format!("I could not reach the model: {e}\nCheck Settings."));
                finish(app, s);
            })
        }
    };
    let (text, order) = agents::split_order(&reply);
    let Some(order) = order else {
        return on_ui(&app, &stop, move |app, s| {
            s.chat().history.push((false, text.clone()));
            s.say(false, &text);
            finish(app, s);
        });
    };
    let total = order.models.len();
    let at = Arc::new(AtomicUsize::new(0));
    let (r, full) = (at.clone(), reply.clone());
    on_ui(&app, &stop, move |app, s| {
        s.chat().history.push((false, full));
        r.store(s.say(false, &text), Ordering::Relaxed);
        app.set_status(format!("Building {total} models…").into());
    });
    let done = AtomicUsize::new(0);
    agents::build_all(&api, &order, 4, &stop, |result| {
        let built = result.map(|m| {
            let written = save(saved.fetch_add(1, Ordering::Relaxed) + 1, &m);
            let pixels = draw(&m);
            (m, pixels, written.err())
        });
        let n = done.fetch_add(1, Ordering::Relaxed) + 1;
        let at = at.clone();
        on_ui(&app, &stop, move |app, s| {
            match built {
                Ok((m, pixels, error)) => {
                    s.add_model(at.load(Ordering::Relaxed), m, &pixels);
                    if let Some(e) = error {
                        s.say(false, &format!("Model not saved to disk: {e}"));
                    }
                }
                Err(e) => {
                    s.say(false, &format!("Failed: {e}"));
                }
            }
            app.set_status(format!("Building models… {n}/{total}").into());
        });
    });
    on_ui(&app, &stop, finish);
}

fn main() -> Result<(), slint::PlatformError> {
    let app = App::new()?;
    let flag = |name: &str| std::env::args().any(|a| a == name);
    STATE.with_borrow_mut(|s| {
        app.set_messages(s.messages.clone().into());
        app.set_chats(s.titles.clone().into());
        s.read_only = flag("--demo");
        if !s.read_only {
            let text = std::fs::read_to_string(data_dir().join("chats.json")).unwrap_or_default();
            s.chats = serde_json::from_str(&text).unwrap_or_default();
        }
        s.open(None, &app);
    });

    let env = |k: &str| std::env::var(k).ok();
    let stored: Settings = std::fs::read_to_string(data_dir().join("settings.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let pick = |name: &str, stored: String, default: &str| env(name).unwrap_or(if stored.is_empty() { default.into() } else { stored });
    app.set_api_url(pick("STUDIFY_API_URL", stored.url, "http://localhost:11434/v1").into());
    app.set_api_model(pick("STUDIFY_MODEL", stored.model, "qwen3:8b").into());
    app.set_api_key(pick("STUDIFY_API_KEY", stored.key, "").into());
    app.set_model_name(app.get_api_model());

    let stop = Rc::new(std::cell::RefCell::new(Arc::new(AtomicBool::new(false))));
    let saved = Arc::new(AtomicUsize::new(last_saved()));
    let halt = |current: &Rc<std::cell::RefCell<Arc<AtomicBool>>>| current.borrow().store(true, Ordering::Relaxed);

    let weak = app.as_weak();
    app.on_save_settings(move || {
        let app = weak.unwrap();
        app.set_model_name(app.get_api_model());
        let s = Settings { url: app.get_api_url().into(), model: app.get_api_model().into(), key: app.get_api_key().into() };
        let dir = data_dir();
        let written = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join("settings.json"), serde_json::to_string(&s).unwrap()));
        if let Err(e) = written {
            STATE.with_borrow_mut(|s| s.say(false, &format!("Settings not saved: {e}")));
        }
    });

    let (weak, current, counter) = (app.as_weak(), stop.clone(), saved.clone());
    app.on_send(move || {
        let app = weak.unwrap();
        let text = app.get_draft().trim().to_string();
        if text.is_empty() || app.get_busy() {
            return;
        }
        app.set_draft("".into());
        app.set_busy(true);
        app.set_status("Thinking…".into());
        let history = STATE.with_borrow_mut(|s| {
            s.say(true, &text);
            s.chat().history.push((true, text));
            s.persist(&app);
            s.chat().history.clone()
        });
        let api = Api { url: app.get_api_url().into(), model: app.get_api_model().into(), key: app.get_api_key().into() };
        let flag = Arc::new(AtomicBool::new(false));
        *current.borrow_mut() = flag.clone();
        let (weak, saved) = (app.as_weak(), counter.clone());
        std::thread::spawn(move || work(weak, api, history, flag, saved));
    });

    let (weak, current) = (app.as_weak(), stop.clone());
    app.on_stop(move || {
        halt(&current);
        let app = weak.unwrap();
        app.set_busy(false);
        app.set_status("Stopped.".into());
        STATE.with_borrow(|s| s.persist(&app));
    });

    let (weak, current) = (app.as_weak(), stop.clone());
    app.on_new_chat(move || {
        halt(&current);
        STATE.with_borrow_mut(|s| s.open(None, &weak.unwrap()));
    });

    let (weak, current) = (app.as_weak(), stop.clone());
    app.on_open_chat(move |i| {
        let app = weak.unwrap();
        if app.get_current_chat() != i {
            halt(&current);
            STATE.with_borrow_mut(|s| s.open(Some(i as usize), &app));
        }
    });

    let (weak, current) = (app.as_weak(), stop.clone());
    app.on_delete_chat(move |i| {
        halt(&current);
        STATE.with_borrow_mut(|s| {
            s.chats.remove(i as usize);
            s.open(None, &weak.unwrap());
        });
    });

    app.on_open_folder(|| {
        let dir = output_dir();
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::process::Command::new("explorer").arg(dir).spawn();
    });

    // `--demo` needs no AI and writes nothing.
    // `--empty`, `--settings` and `--view` are there to pose for screenshots.
    if flag("--demo") && !flag("--empty") {
        let demo: Vec<model::Model> = serde_json::from_str(include_str!("demo.json")).expect("demo.json");
        STATE.with_borrow_mut(|s| {
            s.say(true, "Make me six pets for my zones: sakura, crystal cave, bamboo, garden, volcano and glacier.");
            let at = s.say(false, "Here they are. Sample models built by the kit, no AI involved.");
            for m in demo {
                let pixels = draw(&m);
                s.add_model(at, m, &pixels);
            }
            s.persist(&app);
        });
    }
    app.set_settings(flag("--settings"));
    if flag("--view") {
        app.set_viewing_card(1);
        app.set_viewing_msg(1);
    }

    app.run()
}
