#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agents;
mod export;
mod model;
mod render;

use slint::{Model as _, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel};
use std::rc::Rc;

slint::slint! {
    import { Button, LineEdit, ScrollView } from "std-widgets.slint";

    export struct Card { title: string, preview: image }

    component Field inherits VerticalLayout {
        in property <string> label;
        in property <bool> password;
        in-out property <string> text;
        spacing: 4px;
        Text { text: label; color: #8b92a1; }
        LineEdit { text <=> root.text; input-type: password ? InputType.password : InputType.text; }
    }

    export component App inherits Window {
        title: "Studify";
        preferred-width: 1000px;
        preferred-height: 680px;
        background: #15171c;
        in-out property <string> request: "pets, deep sea theme";
        in-out property <string> count: "12";
        in-out property <string> url;
        in-out property <string> model-name;
        in-out property <string> key;
        in property <string> status;
        in property <bool> busy;
        in property <[Card]> cards;
        callback generate(int);

        HorizontalLayout {
            Rectangle {
                width: 300px;
                background: #1f222a;
                VerticalLayout {
                    padding: 20px;
                    spacing: 10px;
                    alignment: start;
                    Text { text: "Studify"; font-size: 28px; font-weight: 700; color: #5fd068; }
                    Field { label: "Request"; text <=> root.request; }
                    Field { label: "How many"; text <=> root.count; }
                    Field { label: "API URL"; text <=> root.url; }
                    Field { label: "Model"; text <=> root.model-name; }
                    Field { label: "API key (empty for local)"; password: true; text <=> root.key; }
                    Button { text: "Try one sample"; enabled: !busy; clicked => { generate(1); } }
                    Button { text: "Generate all"; primary: true; enabled: !busy; clicked => { generate(root.count.is-float() ? root.count.to-float() : 1); } }
                    Text { text: root.status; color: #8b92a1; wrap: word-wrap; }
                }
            }
            ScrollView {
                content-height: (ceil(cards.length / max(1, floor(self.visible-width / 200px))) * 220px) + 20px;
                for card[i] in cards: Rectangle {
                    property <int> columns: max(1, floor(parent.width / 200px));
                    x: 12px + mod(i, columns) * 200px;
                    y: 12px + floor(i / columns) * 220px;
                    width: 188px;
                    height: 208px;
                    background: #1f222a;
                    border-radius: 12px;
                    Image { y: 6px; x: 6px; width: 176px; height: 176px; source: card.preview; }
                    Text { y: 184px; width: parent.width; horizontal-alignment: center; text: card.title; color: #eceef2; overflow: elide; }
                }
            }
        }
    }
}

const PREVIEW: usize = 256;

fn card(m: &model::Model) -> Card {
    let buffer = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&render::render(m, PREVIEW), PREVIEW as u32, PREVIEW as u32);
    Card { title: m.name.as_str().into(), preview: slint::Image::from_rgba8(buffer) }
}

fn save(m: &model::Model, index: usize) -> std::io::Result<()> {
    std::fs::create_dir_all("studify-export")?;
    std::fs::write(format!("studify-export/{index:03} {}.luau", export::safe_name(&m.name)), export::luau(m))
}

fn main() -> Result<(), slint::PlatformError> {
    let app = App::new()?;
    let env = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.into());
    app.set_url(env("STUDIFY_API_URL", "http://localhost:11434/v1").into());
    app.set_model_name(env("STUDIFY_MODEL", "qwen3:8b").into());
    app.set_key(env("STUDIFY_API_KEY", "").into());
    app.set_status("Demo model. Results are saved in studify-export/.".into());
    let demo = model::parse(include_str!("demo.json")).expect("bundled demo");
    app.set_cards(ModelRc::new(VecModel::from(vec![card(&demo)])));

    let weak = app.as_weak();
    app.on_generate(move |n| {
        let app = weak.unwrap();
        let count = n.clamp(1, 200) as usize;
        let api = agents::Api { url: app.get_url().into(), model: app.get_model_name().into(), key: app.get_key().into() };
        let request: String = app.get_request().into();
        app.set_busy(true);
        app.set_status(format!("Planning {count}...").into());
        app.set_cards(ModelRc::from(Rc::new(VecModel::<Card>::default())));
        let weak = weak.clone();
        std::thread::spawn(move || {
            let ui = weak.clone();
            agents::run(api, request, count, move |result| {
                let ui = ui.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(app) = ui.upgrade() else { return };
                    let cards = app.get_cards();
                    let cards_vec = cards.as_any().downcast_ref::<VecModel<Card>>().expect("set above");
                    match result {
                        Ok(m) => {
                            let status = match save(&m, cards_vec.row_count() + 1) {
                                Ok(()) => format!("{} done", cards_vec.row_count() + 1),
                                Err(e) => format!("could not save: {e}"),
                            };
                            cards_vec.push(card(&m));
                            app.set_status(status.into());
                        }
                        Err(e) => {
                            cards_vec.push(Card { title: format!("Failed: {e}").into(), preview: Default::default() });
                            app.set_status(e.into());
                        }
                    }
                });
            });
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(app) = weak.upgrade() {
                    app.set_busy(false);
                }
            });
        });
    });
    app.run()
}
