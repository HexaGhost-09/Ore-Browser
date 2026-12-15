use eframe::egui;
use ore_browser_core::{BrowserState, LoadState, TabId};

const ADDRESS_BAR_ID: &str = "ore-address-bar";

struct OreBrowserApp {
    browser: BrowserState,
    address: String,
    status: String,
    bookmarks: Vec<String>,
}

impl OreBrowserApp {
    fn new(context: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.selection.bg_fill = egui::Color32::from_rgb(190, 83, 38);
        visuals.widgets.active.bg_fill = egui::Color32::from_rgb(190, 83, 38);
        context.egui_ctx.set_visuals(visuals);

        let mut browser = BrowserState::new();
        browser.create_tab();

        Self {
            browser,
            address: String::new(),
            status: "Ready · Orion rendering integration pending".to_owned(),
            bookmarks: Vec::new(),
        }
    }

    fn sync_address(&mut self) {
        self.address = self
            .browser
            .active_tab()
            .and_then(|tab| tab.url())
            .unwrap_or_default()
            .to_owned();
    }

    fn new_tab(&mut self) {
        self.browser.create_tab();
        self.address.clear();
        self.status = "New tab".to_owned();
    }

    fn close_tab(&mut self, id: TabId) {
        match self.browser.close_tab(id) {
            Ok(()) => {
                if self.browser.tabs().is_empty() {
                    self.browser.create_tab();
                }
                self.sync_address();
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    fn navigate(&mut self) {
        let input = self.address.trim();
        if input.is_empty() {
            return;
        }

        let target = normalize_input(input);
        match self.browser.navigate_active(&target) {
            Ok(()) => {
                self.address = target;
                self.status =
                    "Navigation queued in browser state · page rendering is not connected"
                        .to_owned();
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    fn activate_tab(&mut self, id: TabId) {
        if self.browser.activate_tab(id).is_ok() {
            self.sync_address();
        }
    }

    fn toggle_bookmark(&mut self) {
        let Some(url) = self
            .browser
            .active_tab()
            .and_then(|tab| tab.url())
            .map(str::to_owned)
        else {
            self.status = "Open a page before bookmarking it".to_owned();
            return;
        };

        if let Some(index) = self.bookmarks.iter().position(|item| item == &url) {
            self.bookmarks.remove(index);
            self.status = "Bookmark removed".to_owned();
        } else {
            self.bookmarks.push(url);
            self.status = "Bookmark added for this session".to_owned();
        }
    }
}

fn normalize_input(input: &str) -> String {
    if input.contains("://") {
        input.to_owned()
    } else if input == "localhost"
        || input.starts_with("localhost:")
        || input.parse::<std::net::IpAddr>().is_ok()
    {
        format!("http://{input}")
    } else if input.contains('.') && !input.chars().any(char::is_whitespace) {
        format!("https://{input}")
    } else {
        let encoded = input.split_whitespace().collect::<Vec<_>>().join("+");
        format!("https://duckduckgo.com/?q={encoded}")
    }
}

impl eframe::App for OreBrowserApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let context = ui.ctx().clone();

        if context.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::T)) {
            self.new_tab();
        }
        if context.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::W)) {
            if let Some(id) = self.browser.active_tab_id() {
                self.close_tab(id);
            }
        }
        if context.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::L)) {
            context.memory_mut(|memory| memory.request_focus(egui::Id::new(ADDRESS_BAR_ID)));
        }
        if context.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::D)) {
            self.toggle_bookmark();
        }
        if context.input(|i| i.modifiers.ctrl && i.key_pressed(egui::Key::R)) {
            match self.browser.reload_active() {
                Ok(_) => {
                    self.status = "Reload requested · awaiting engine integration".to_owned()
                }
                Err(error) => self.status = error.to_string(),
            }
        }
        if context.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowLeft)) {
            if self.browser.go_back().is_ok() {
                self.sync_address();
            }
        }
        if context.input(|i| i.modifiers.alt && i.key_pressed(egui::Key::ArrowRight)) {
            if self.browser.go_forward().is_ok() {
                self.sync_address();
            }
        }

        egui::Panel::top("ore-tabs").show(ui.ctx(), |ui| {
            ui.add_space(5.0);
            ui.horizontal_wrapped(|ui| {
                let active = self.browser.active_tab_id();
                let tabs: Vec<(TabId, String, bool)> = self
                    .browser
                    .tabs()
                    .iter()
                    .map(|tab| {
                        let label = if tab.is_pinned() {
                            format!("◆ {}", tab.title())
                        } else {
                            tab.url().unwrap_or(tab.title()).to_owned()
                        };
                        (tab.id(), label, tab.is_pinned())
                    })
                    .collect();

                for (id, label, pinned) in tabs {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(active == Some(id), label).clicked() {
                            self.activate_tab(id);
                        }
                        if !pinned
                            && ui
                                .small_button("×")
                                .on_hover_text("Close tab")
                                .clicked()
                        {
                            self.close_tab(id);
                        }
                    });
                }
                if ui.button("+").on_hover_text("New tab · Ctrl+T").clicked() {
                    self.new_tab();
                }
            });
            ui.add_space(5.0);
        });

        egui::Panel::top("ore-navigation").show(ui.ctx(), |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let can_back = self
                    .browser
                    .active_tab()
                    .is_some_and(|tab| tab.can_go_back());
                let can_forward = self
                    .browser
                    .active_tab()
                    .is_some_and(|tab| tab.can_go_forward());

                if ui
                    .add_enabled(can_back, egui::Button::new("←"))
                    .on_hover_text("Back · Alt+Left")
                    .clicked()
                {
                    let _ = self.browser.go_back();
                    self.sync_address();
                }
                if ui
                    .add_enabled(can_forward, egui::Button::new("→"))
                    .on_hover_text("Forward · Alt+Right")
                    .clicked()
                {
                    let _ = self.browser.go_forward();
                    self.sync_address();
                }

                let loading = self
                    .browser
                    .active_tab()
                    .is_some_and(|tab| tab.load_state() == LoadState::Loading);
                if loading {
                    if ui.button("■").on_hover_text("Stop").clicked() {
                        let _ = self.browser.stop_active();
                        self.status = "Navigation stopped in browser state".to_owned();
                    }
                } else if ui.button("↻").on_hover_text("Reload · Ctrl+R").clicked() {
                    match self.browser.reload_active() {
                        Ok(_) => {
                            self.status =
                                "Reload requested · awaiting engine integration".to_owned()
                        }
                        Err(error) => self.status = error.to_string(),
                    }
                }

                let width = (ui.available_width() - 105.0).max(180.0);
                let response = ui.add_sized(
                    [width, 32.0],
                    egui::TextEdit::singleline(&mut self.address)
                        .id_salt(ADDRESS_BAR_ID)
                        .hint_text("Search or enter address"),
                );
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.navigate();
                }
                if ui.button("Go").clicked() {
                    self.navigate();
                }

                let bookmarked = self
                    .browser
                    .active_tab()
                    .and_then(|tab| tab.url())
                    .is_some_and(|url| self.bookmarks.iter().any(|item| item == url));
                if ui
                    .button(if bookmarked { "★" } else { "☆" })
                    .on_hover_text("Bookmark · Ctrl+D")
                    .clicked()
                {
                    self.toggle_bookmark();
                }

                if ui
                    .button(
                        if self
                            .browser
                            .active_tab()
                            .is_some_and(|tab| tab.is_pinned())
                        {
                            "Unpin"
                        } else {
                            "Pin"
                        },
                    )
                    .clicked()
                {
                    let pinned = self
                        .browser
                        .active_tab()
                        .is_some_and(|tab| !tab.is_pinned());
                    let _ = self.browser.set_active_pinned(pinned);
                }
            });
            ui.add_space(5.0);
        });

        egui::Panel::bottom("ore-status").show(ui.ctx(), |ui| {
            ui.horizontal(|ui| {
                ui.label("ORE Browser");
                ui.separator();
                ui.label(&self.status);
            });
        });

        egui::CentralPanel::default().show(ui, |ui| {
            let current_url = self
                .browser
                .active_tab()
                .and_then(|tab| tab.url())
                .map(str::to_owned);

            if let Some(url) = current_url {
                ui.vertical_centered(|ui| {
                    ui.add_space(80.0);
                    ui.heading("ORE Browser");
                    ui.add_space(10.0);
                    ui.label("Navigation is tracked by the native browser shell.");
                    ui.monospace(url);
                    ui.add_space(8.0);
                    ui.weak("Orion page rendering is not connected in this build yet.");
                });
            } else {
                ui.vertical_centered(|ui| {
                    ui.add_space(55.0);
                    ui.heading("ORE Browser");
                    ui.label("A focused, native browsing workspace");
                    ui.add_space(20.0);
                    ui.label("Search the web or enter a website address above.");
                    ui.add_space(24.0);

                    if !self.bookmarks.is_empty() {
                        ui.heading("Bookmarks · this session");
                        let bookmarks = self.bookmarks.clone();
                        for bookmark in bookmarks {
                            if ui.link(&bookmark).clicked() {
                                self.address = bookmark;
                                self.navigate();
                            }
                        }
                    }

                    ui.add_space(12.0);
                    ui.weak("Pages will appear here when the Orion engine adapter is integrated.");
                });
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "ORE Browser",
        options,
        Box::new(|context| Ok(Box::new(OreBrowserApp::new(context)))),
    )
}
