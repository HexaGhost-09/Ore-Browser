use eframe::egui;
use ore_browser_core::{BrowserState, TabId};

const ADDRESS_BAR_ID: &str = "ore-address-bar";

struct OreBrowserApp {
    browser: BrowserState,
    address: String,
    status: String,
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
            status: "Orion rendering is not connected yet.".to_owned(),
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

    fn close_active_tab(&mut self) {
        if let Some(id) = self.browser.active_tab_id() {
            let _ = self.browser.close_tab(id);
        }

        if self.browser.tabs().is_empty() {
            self.browser.create_tab();
        }

        self.sync_address();
    }

    fn navigate(&mut self) {
        let input = self.address.trim();
        if input.is_empty() {
            return;
        }

        let target = if input.contains("://") {
            input.to_owned()
        } else if input.contains('.') && !input.chars().any(char::is_whitespace) {
            format!("https://{input}")
        } else {
            self.status = "Search is not available until networking is implemented.".to_owned();
            return;
        };

        match self.browser.navigate_active(&target) {
            Ok(()) => {
                self.address = target;
                self.status =
                    "Navigation recorded. Orion is not connected, so no page was loaded."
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
}

impl eframe::App for OreBrowserApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let context = ui.ctx().clone();

        if context.input(|input| input.modifiers.ctrl && input.key_pressed(egui::Key::T)) {
            self.new_tab();
        }

        if context.input(|input| input.modifiers.ctrl && input.key_pressed(egui::Key::W)) {
            self.close_active_tab();
        }

        if context.input(|input| input.modifiers.ctrl && input.key_pressed(egui::Key::L)) {
            context.memory_mut(|memory| {
                memory.request_focus(egui::Id::new(ADDRESS_BAR_ID));
            });
        }

        if context.input(|input| input.modifiers.alt && input.key_pressed(egui::Key::ArrowLeft)) {
            if self.browser.go_back().is_ok() {
                self.sync_address();
            }
        }

        if context.input(|input| input.modifiers.alt && input.key_pressed(egui::Key::ArrowRight)) {
            if self.browser.go_forward().is_ok() {
                self.sync_address();
            }
        }

        egui::TopBottomPanel::top("ore-tabs").show(&context, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let active = self.browser.active_tab_id();
                let tabs: Vec<(TabId, String)> = self
                    .browser
                    .tabs()
                    .iter()
                    .map(|tab| {
                        let label = tab.url().unwrap_or(tab.title()).to_owned();
                        (tab.id(), label)
                    })
                    .collect();

                for (id, label) in tabs {
                    ui.horizontal(|ui| {
                        if ui.selectable_label(active == Some(id), label).clicked() {
                            self.activate_tab(id);
                        }

                        if ui.small_button("×").clicked() {
                            let _ = self.browser.close_tab(id);
                            if self.browser.tabs().is_empty() {
                                self.browser.create_tab();
                            }
                            self.sync_address();
                        }
                    });
                }

                if ui.button("+").on_hover_text("New tab (Ctrl+T)").clicked() {
                    self.new_tab();
                }
            });
            ui.add_space(4.0);
        });

        egui::TopBottomPanel::top("ore-navigation").show(&context, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let can_go_back = self
                    .browser
                    .active_tab()
                    .is_some_and(|tab| tab.can_go_back());
                let can_go_forward = self
                    .browser
                    .active_tab()
                    .is_some_and(|tab| tab.can_go_forward());

                if ui
                    .add_enabled(can_go_back, egui::Button::new("←"))
                    .on_hover_text("Back (Alt+Left)")
                    .clicked()
                {
                    let _ = self.browser.go_back();
                    self.sync_address();
                }

                if ui
                    .add_enabled(can_go_forward, egui::Button::new("→"))
                    .on_hover_text("Forward (Alt+Right)")
                    .clicked()
                {
                    let _ = self.browser.go_forward();
                    self.sync_address();
                }

                ui.add_enabled(false, egui::Button::new("↻"))
                    .on_hover_text("Reload becomes available after engine integration");

                let width = (ui.available_width() - 64.0).max(180.0);
                let address_response = ui.add_sized(
                    [width, 30.0],
                    egui::TextEdit::singleline(&mut self.address)
                        .id(egui::Id::new(ADDRESS_BAR_ID))
                        .hint_text("Search or enter address"),
                );

                if address_response.lost_focus()
                    && ui.input(|input| input.key_pressed(egui::Key::Enter))
                {
                    self.navigate();
                }

                if ui.button("Go").clicked() {
                    self.navigate();
                }
            });
            ui.add_space(6.0);
        });

        egui::TopBottomPanel::bottom("ore-status").show(&context, |ui| {
            ui.horizontal(|ui| {
                ui.label("ORE Browser · Development build");
                ui.separator();
                ui.label(&self.status);
            });
        });

        egui::CentralPanel::default().show(&context, |ui| {
            ui.centered_and_justified(|ui| {
                ui.vertical_centered(|ui| {
                    ui.heading("ORE Browser");
                    ui.add_space(8.0);
                    ui.label("Native browser shell is running.");
                    ui.label("Website rendering will be provided by Orion.");
                    ui.add_space(12.0);
                    ui.weak("This build does not load or display web pages yet.");
                });
            });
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
