//! The window. Warm paper and one brick red, no purple gradients were harmed.
slint::slint! {
    #[edition = "1.19"]
    import { ScrollView, Palette } from "std-widgets.slint";

    export struct Card { name: string, preview: image }
    export struct Msg { user: bool, text: string, cards: [Card] }

    global T {
        out property <color> paper: #faf8f4;
        out property <color> side: #f0ece4;
        out property <color> white: #ffffff;
        out property <color> ink: #262320;
        out property <color> soft: #67615a;
        out property <color> line: #ddd7cc;
        out property <color> hover: #e6e1d7;
        out property <color> accent: #c2462b;
        out property <color> sky: #cdeaff;
        out property <string> title: "Bahnschrift";
    }

    component Icon inherits Path {
        width: 18px; height: 18px;
        viewbox-width: 24; viewbox-height: 24;
        stroke: T.ink; stroke-width: 1.7px; stroke-line-cap: round; fill: transparent;
    }

    component Brick inherits Rectangle {
        width: 26px; height: 24px;
        Rectangle { x: 4px; y: 0; width: 7px; height: 7px; border-radius: 2px; background: T.accent; }
        Rectangle { x: 15px; y: 0; width: 7px; height: 7px; border-radius: 2px; background: T.accent; }
        Rectangle { x: 0; y: 5px; width: 26px; height: 19px; border-radius: 5px; background: T.accent; }
    }

    component Clickable inherits Rectangle {
        in property <string> label;
        out property <bool> hovered: touch.has-hover;
        callback clicked;
        forward-focus: focus;
        accessible-role: button;
        accessible-label: root.label;
        accessible-action-default => { root.clicked(); }
        touch := TouchArea { mouse-cursor: pointer; clicked => { root.clicked(); } }
        focus := FocusScope {
            key-pressed(e) => { if (e.text == "\n" || e.text == " ") { root.clicked(); return accept; } reject }
        }
        Rectangle { border-width: focus.has-focus ? 2px : 0; border-color: T.accent; border-radius: root.border-radius; }
        @children
    }

    component Row inherits Clickable {
        in property <string> icon;
        in property <bool> active;
        height: 36px; border-radius: 8px;
        background: active || self.hovered ? T.hover : transparent;
        HorizontalLayout {
            padding-left: 10px; padding-right: 10px; spacing: 10px;
            if root.icon != "": VerticalLayout { alignment: center; Icon { commands: root.icon; } }
            Text { text: root.label; color: T.ink; font-size: 14px; vertical-alignment: center; overflow: elide; horizontal-stretch: 1; }
        }
    }

    component Button inherits Clickable {
        in property <bool> primary;
        height: 36px; border-radius: 8px;
        min-width: caption.preferred-width + 28px;
        background: primary ? (self.hovered ? T.accent.darker(10%) : T.accent) : (self.hovered ? T.hover : T.white);
        border-width: primary ? 0 : 1px; border-color: T.line;
        caption := Text { text: root.label; color: root.primary ? T.white : T.ink; font-size: 14px; }
    }

    component Field inherits VerticalLayout {
        in property <string> label;
        in property <InputType> kind;
        in-out property <string> text <=> input.text;
        spacing: 6px;
        Text { text: root.label; color: T.soft; font-size: 13px; }
        Rectangle {
            height: 40px; border-radius: 8px; background: T.white;
            border-width: input.has-focus ? 2px : 1px; border-color: input.has-focus ? T.accent : T.line;
            input := TextInput {
                x: 12px; width: parent.width - 24px; height: 100%;
                vertical-alignment: center; single-line: true; input-type: root.kind;
                color: T.ink; font-size: 14px; accessible-label: root.label;
                selection-background-color: T.sky; selection-foreground-color: T.ink;
            }
        }
    }

    component Composer inherits Rectangle {
        in-out property <string> draft <=> input.text;
        in property <bool> busy;
        callback send();
        callback stop();
        height: clamp(input.preferred-height, 24px, 144px) + 66px;
        border-radius: 20px; background: T.white;
        border-width: 1px; border-color: input.has-focus ? T.soft : T.line;
        TouchArea { mouse-cursor: text; clicked => { input.focus(); } }
        if input.text == "": Text { x: 18px; y: 16px; text: "Describe the models you want…"; color: T.soft; font-size: 15px; }
        area := Flickable {
            x: 18px; y: 16px; width: parent.width - 36px; height: parent.height - 66px;
            content-height: max(self.height, input.preferred-height);
            input := TextInput {
                width: area.width; height: area.content-height;
                single-line: false; wrap: word-wrap; color: T.ink; font-size: 15px;
                selection-background-color: T.sky; selection-foreground-color: T.ink;
                accessible-label: "Message";
                cursor-position-changed(p) => {
                    area.content-y = clamp(area.content-y, -p.y, area.height - p.y - 24px);
                }
                key-pressed(e) => {
                    if (e.text == "\n" && !e.modifiers.shift) { root.send(); return accept; }
                    reject
                }
            }
        }
        Text { x: 18px; y: parent.height - 32px; text: "Enter to send, Shift+Enter for a new line"; color: T.soft; font-size: 12px; }
        Clickable {
            x: parent.width - 46px; y: parent.height - 46px; width: 34px; height: 34px; border-radius: 17px;
            label: root.busy ? "Stop" : "Send";
            background: root.busy || input.text != "" ? T.accent : T.line;
            clicked => { if (root.busy) { root.stop(); } else { root.send(); } }
            if !root.busy: Icon { stroke: T.white; stroke-width: 2.4px; commands: "M 12 19 L 12 5 M 6 11 L 12 5 L 18 11"; }
            if root.busy: Rectangle { width: 11px; height: 11px; border-radius: 2px; background: T.white; }
        }
    }

    export component App inherits Window {
        title: "Studify";
        preferred-width: 1180px;
        preferred-height: 780px;
        min-width: 820px;
        min-height: 560px;
        background: T.paper;
        default-font-size: 15px;
        default-font-family: "Segoe UI";

        in property <[Msg]> messages;
        in property <[string]> chats;
        in property <int> current-chat;
        in property <string> status;
        in property <bool> busy;
        in property <string> model-name;
        in-out property <bool> settings;
        in-out property <int> viewing-msg: -1;
        in-out property <int> viewing-card;
        in-out property <string> api-url;
        in-out property <string> api-model;
        in-out property <string> api-key;
        in-out property <string> draft;
        callback send();
        callback stop();
        callback new-chat();
        callback open-chat(int);
        callback delete-chat(int);
        callback save-settings();
        callback open-folder();

        init => { Palette.color-scheme = ColorScheme.light; }

        HorizontalLayout {
            Rectangle {
                width: 248px;
                background: T.side;
                VerticalLayout {
                    padding: 12px; spacing: 4px;
                    HorizontalLayout {
                        height: 40px; spacing: 10px; padding-left: 6px;
                        VerticalLayout { alignment: center; Brick { } }
                        Text { text: "Studify"; color: T.ink; font-family: T.title; font-size: 21px; font-weight: 700; vertical-alignment: center; }
                    }
                    Rectangle { height: 8px; }
                    Row { label: "New chat"; icon: "M 12 5 L 12 19 M 5 12 L 19 12"; clicked => { root.new-chat(); root.settings = false; } }
                    Row { label: "Models folder"; icon: "M 3 6 L 9 6 L 11 8 L 21 8 L 21 19 L 3 19 Z"; clicked => { root.open-folder(); } }
                    Rectangle { height: 14px; }
                    if root.chats.length > 0: HorizontalLayout { padding-left: 10px; Text { text: "Recent"; color: T.soft; font-size: 12px; } }
                    ScrollView {
                        vertical-stretch: 1;
                        VerticalLayout {
                            alignment: start; spacing: 2px;
                            for chat[i] in root.chats: HorizontalLayout {
                                spacing: 2px;
                                Row { label: chat; active: i == root.current-chat && !root.settings; horizontal-stretch: 1; clicked => { root.settings = false; root.open-chat(i); } }
                                if i == root.current-chat: Clickable {
                                    width: 32px; height: 36px; border-radius: 8px; label: "Delete chat";
                                    background: self.hovered ? T.hover : transparent;
                                    clicked => { root.delete-chat(i); }
                                    Icon { width: 16px; height: 16px; stroke: T.soft; commands: "M 5 7 L 19 7 M 10 4 L 14 4 M 7 7 L 8 20 L 16 20 L 17 7"; }
                                }
                            }
                        }
                    }
                    Row {
                        label: "Settings"; active: root.settings;
                        icon: "M 4 7 L 14 7 M 18 7 L 20 7 M 4 17 L 6 17 M 10 17 L 20 17 M 16 5 L 16 9 M 8 15 L 8 19";
                        clicked => { root.settings = true; }
                    }
                    HorizontalLayout { padding-left: 10px; Text { text: root.model-name; color: T.soft; font-size: 12px; overflow: elide; } }
                }
            }

            if !root.settings: main := Rectangle {
                property <bool> empty: root.messages.length == 0;
                property <length> column: min(760px, self.width - 48px);

                if main.empty: Rectangle {
                    VerticalLayout {
                        x: (parent.width - self.width) / 2; width: main.column;
                        alignment: center; spacing: 22px; padding-bottom: 60px;
                        Text { text: "What are we building today?"; color: T.ink; font-family: T.title; font-size: 34px; horizontal-alignment: center; }
                        Composer { draft <=> root.draft; busy: root.busy; send => { root.send(); } stop => { root.stop(); } }
                        HorizontalLayout {
                            alignment: center; spacing: 8px;
                            for idea in ["12 cute pets for a sakura zone", "5 lava dragons, one legendary", "8 farm props"]: Button {
                                label: idea; clicked => { root.draft = idea; }
                            }
                        }
                    }
                }

                if !main.empty: VerticalLayout {
                    padding-bottom: 16px;
                    list := ScrollView {
                        content-height: max(self.visible-height, thread.preferred-height);
                        // chase the newest message
                        changed content-height => { self.content-y = self.visible-height - self.content-height; }
                        thread := VerticalLayout {
                            width: list.visible-width;
                            padding-left: (self.width - main.column) / 2;
                            padding-right: (self.width - main.column) / 2;
                            padding-top: 28px; padding-bottom: 28px; spacing: 20px; alignment: start;
                            for msg[m] in root.messages: HorizontalLayout {
                                alignment: msg.user ? end : stretch;
                                spacing: 14px;
                                if !msg.user: VerticalLayout { alignment: start; Brick { } }
                                if msg.user: Rectangle {
                                    background: T.side; border-radius: 18px;
                                    width: min(560px, probe.preferred-width + 34px);
                                    height: said.preferred-height + 20px;
                                    probe := Text { text: msg.text; visible: false; }
                                    said := TextInput {
                                        x: 17px; y: 10px; width: parent.width - 34px;
                                        text: msg.text; read-only: true; single-line: false; wrap: word-wrap; color: T.ink;
                                    }
                                }
                                if !msg.user: VerticalLayout {
                                    spacing: 14px; alignment: start;
                                    property <length> room: main.column - 40px;
                                    // a TextInput only so errors can be copied into a search bar at 2am
                                    if msg.text != "": TextInput {
                                        width: parent.room; text: msg.text; read-only: true; single-line: false; wrap: word-wrap; color: T.ink;
                                        selection-background-color: T.sky; selection-foreground-color: T.ink;
                                    }
                                    if msg.cards.length > 0: grid := Rectangle {
                                        property <int> columns: max(1, floor((parent.room + 12px) / 184px));
                                        property <length> cell: (parent.room - (self.columns - 1) * 12px) / self.columns;
                                        height: ceil(msg.cards.length / self.columns) * (self.cell + 46px) - 12px;
                                        for card[i] in msg.cards: Clickable {
                                            x: mod(i, grid.columns) * (grid.cell + 12px);
                                            y: floor(i / grid.columns) * (grid.cell + 46px);
                                            width: grid.cell; height: grid.cell + 34px; border-radius: 14px;
                                            label: card.name;
                                            background: T.white; border-width: 1px; border-color: self.hovered ? T.soft : T.line;
                                            clicked => { root.viewing-card = i; root.viewing-msg = m; }
                                            Rectangle { x: 5px; y: 5px; width: parent.width - 10px; height: parent.width - 10px; border-radius: 10px; background: T.sky; }
                                            Image { x: 9px; y: 9px; width: parent.width - 18px; height: parent.width - 18px; source: card.preview; }
                                            Text { x: 10px; y: parent.width; width: parent.width - 20px; height: 28px; text: card.name; color: T.ink; font-size: 13px; vertical-alignment: center; horizontal-alignment: center; overflow: elide; }
                                        }
                                    }
                                }
                            }
                            if root.status != "": HorizontalLayout { padding-left: 40px; Text { text: root.status; color: T.soft; font-size: 13px; } }
                        }
                    }
                    Rectangle {
                        height: reply.height;
                        reply := Composer { width: main.column; draft <=> root.draft; busy: root.busy; send => { root.send(); } stop => { root.stop(); } }
                    }
                }
            }

            if root.settings: Rectangle {
                VerticalLayout {
                    x: (parent.width - self.width) / 2; width: min(520px, parent.width - 48px);
                    alignment: center; spacing: 16px;
                    Text { text: "Connect a model"; color: T.ink; font-family: T.title; font-size: 30px; }
                    Text { text: "Any OpenAI-compatible API, on this computer or hosted."; color: T.soft; wrap: word-wrap; }
                    HorizontalLayout {
                        spacing: 8px; alignment: start;
                        Button { label: "Ollama"; clicked => { root.api-url = "http://localhost:11434/v1"; } }
                        Button { label: "LM Studio"; clicked => { root.api-url = "http://localhost:1234/v1"; } }
                        Button { label: "llama.cpp"; clicked => { root.api-url = "http://localhost:8080/v1"; } }
                    }
                    Field { label: "API URL"; text <=> root.api-url; }
                    Field { label: "Model name"; text <=> root.api-model; }
                    Field { label: "API key (empty for local)"; kind: InputType.password; text <=> root.api-key; }
                    Text { text: "The key is saved in your Windows user folder and only sent to this URL."; color: T.soft; font-size: 12px; wrap: word-wrap; }
                    HorizontalLayout { alignment: start; Button { primary: true; label: "Save and chat"; clicked => { root.save-settings(); root.settings = false; } } }
                }
            }
        }

        if root.viewing-msg >= 0 && root.viewing-msg < root.messages.length: Rectangle {
            property <Card> card: root.messages[root.viewing-msg].cards[root.viewing-card];
            property <length> side: min(520px, root.height - 180px);
            background: #262320b0;
            TouchArea { clicked => { root.viewing-msg = -1; } }
            sheet := Rectangle {
                width: parent.side + 40px; height: parent.side + 100px;
                border-radius: 18px; background: T.white;
                TouchArea { }
                Rectangle { x: 20px; y: 20px; width: parent.width - 40px; height: self.width; border-radius: 12px; background: T.sky; }
                Image { x: 20px; y: 20px; width: parent.width - 40px; height: self.width; source: card.preview; }
                HorizontalLayout {
                    x: 20px; y: parent.height - 58px; width: parent.width - 40px; height: 36px; spacing: 8px;
                    Text { text: card.name; color: T.ink; font-family: T.title; font-size: 20px; vertical-alignment: center; horizontal-stretch: 1; overflow: elide; }
                    Button { label: "Open folder"; clicked => { root.open-folder(); } }
                    Button { primary: true; label: "Close"; clicked => { root.viewing-msg = -1; } }
                }
            }
        }
    }
}
