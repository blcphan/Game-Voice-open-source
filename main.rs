#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, pos2, Color32, RichText, Stroke};
use global_hotkey::{hotkey::{Code, HotKey}, GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};
use std::time::{Duration, Instant};
use sysinfo::{ProcessesToUpdate, System};

const BG: Color32 = Color32::from_rgb(11, 13, 20);
const CARD: Color32 = Color32::from_rgb(31, 37, 56);
const CYAN: Color32 = Color32::from_rgb(34, 228, 255);
const PINK: Color32 = Color32::from_rgb(255, 122, 162);
const GREEN: Color32 = Color32::from_rgb(125, 255, 176);
const PURPLE: Color32 = Color32::from_rgb(201, 155, 255);
const MUTE: Color32 = Color32::from_rgb(163, 172, 186);

const CATEGORIES: [(&str, Color32); 3] =
    [("PvP", PINK), ("Chill & Farm", GREEN), ("Just Chatting", PURPLE)];

// (room name, category index, players) - sample data until we have a server
const ROOMS: [(&str, usize, &str); 4] = [
    ("Farm Crew #3", 1, "3/6"),
    ("Arena #1", 0, "4/5"),
    ("Cozy Base", 1, "3/6"),
    ("Late Night Talk", 2, "5/8"),
];

const GAMES: [(&str, &str); 5] = [
    ("Minecraft.Windows.exe", "MINECRAFT"),
    ("javaw.exe", "MINECRAFT"),
    ("cs2.exe", "COUNTER-STRIKE 2"),
    ("RobloxPlayerBeta.exe", "ROBLOX"),
    ("notepad.exe", "NOTEPAD (TEST)"),
];

struct App {
    visible: bool,
    toggle: Arc<AtomicBool>,
    _hotkeys: GlobalHotKeyManager,
    system: System,
    last_scan: Option<Instant>,
    game: &'static str,
    search: String,
    filter: Option<usize>,
    joined: Option<usize>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());

        let hotkeys = GlobalHotKeyManager::new().expect("hotkey manager");
        hotkeys.register(HotKey::new(None, Code::F8)).expect("F8 is used by another program");

        let toggle = Arc::new(AtomicBool::new(false));
        let flag = toggle.clone();
        let ctx = cc.egui_ctx.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |e: GlobalHotKeyEvent| {
            if e.state == HotKeyState::Pressed {
                flag.store(true, Ordering::SeqCst);
                ctx.request_repaint();
            }
        }));

        Self {
            visible: true,
            toggle,
            _hotkeys: hotkeys,
            system: System::new(),
            last_scan: None,
            game: "NO GAME DETECTED",
            search: String::new(),
            filter: None,
            joined: None,
        }
    }

    fn scan_games(&mut self) {
        if self.last_scan.is_some_and(|t| t.elapsed() < Duration::from_secs(3)) {
            return;
        }
        self.last_scan = Some(Instant::now());
        self.system.refresh_processes(ProcessesToUpdate::All, true);
        self.game = GAMES
            .iter()
            .find(|(exe, _)| {
                self.system
                    .processes()
                    .values()
                    .any(|p| p.name().to_string_lossy().eq_ignore_ascii_case(exe))
            })
            .map_or("NO GAME DETECTED", |(_, name)| *name);
    }

    fn draw_shape(&self, ctx: &egui::Context) {
        let w = ctx.screen_rect().width();
        let rx = w - 228.0;
        let painter = ctx.layer_painter(egui::LayerId::background());
        let fill = |points: Vec<egui::Pos2>| {
            painter.add(egui::Shape::convex_polygon(points, BG, Stroke::NONE));
        };

        fill(vec![pos2(0.0, 0.0), pos2(260.0, 0.0), pos2(260.0, 496.0), pos2(236.0, 520.0), pos2(0.0, 520.0)]);
        fill(vec![pos2(260.0, 0.0), pos2(rx, 0.0), pos2(rx, 48.0), pos2(260.0, 48.0)]);
        fill(vec![pos2(rx, 0.0), pos2(w, 0.0), pos2(w, 400.0), pos2(rx + 24.0, 400.0), pos2(rx, 376.0)]);
        fill(vec![pos2(260.0, 48.0), pos2(284.0, 48.0), pos2(260.0, 72.0)]);
        fill(vec![pos2(rx - 24.0, 48.0), pos2(rx, 48.0), pos2(rx, 72.0)]);

        let edge = vec![
            pos2(0.0, 520.0), pos2(236.0, 520.0), pos2(260.0, 496.0), pos2(260.0, 72.0),
            pos2(284.0, 48.0), pos2(rx - 24.0, 48.0), pos2(rx, 72.0), pos2(rx, 376.0),
            pos2(rx + 24.0, 400.0), pos2(w, 400.0),
        ];
        painter.add(egui::Shape::line(edge, Stroke::new(2.0, CYAN)));

        painter.text(
            pos2(w / 2.0, 24.0),
            egui::Align2::CENTER_CENTER,
            self.game,
            egui::FontId::proportional(20.0),
            Color32::WHITE,
        );
    }

    fn left_panel(&mut self, ctx: &egui::Context) {
        egui::Area::new(egui::Id::new("left")).fixed_pos(pos2(12.0, 12.0)).show(ctx, |ui| {
            ui.set_width(236.0);
            ui.label(RichText::new("Voice Rooms").color(CYAN).strong());
            ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Search rooms").desired_width(228.0));

            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut self.filter, None, "All");
                for (i, (name, _)) in CATEGORIES.iter().enumerate() {
                    ui.selectable_value(&mut self.filter, Some(i), *name);
                }
            });
            ui.separator();

            let search = self.search.to_lowercase();
            for (i, (name, cat, players)) in ROOMS.iter().enumerate() {
                if self.filter.is_some_and(|f| f != *cat) || !name.to_lowercase().contains(&search) {
                    continue;
                }
                let (category, color) = CATEGORIES[*cat];
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(*name).color(Color32::WHITE));
                        ui.label(RichText::new(format!("{category} · {players}")).color(color).small());
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let joined = self.joined == Some(i);
                        let text = if joined { "Leave" } else { "Join" };
                        let button = egui::Button::new(RichText::new(text).color(if joined { PINK } else { CYAN }));
                        if ui.add(button.fill(CARD)).clicked() {
                            self.joined = if joined { None } else { Some(i) };
                        }
                    });
                });
                ui.add_space(4.0);
            }
        });
    }

    fn right_panel(&self, ctx: &egui::Context) {
        let x = ctx.screen_rect().width() - 216.0;
        egui::Area::new(egui::Id::new("right")).fixed_pos(pos2(x, 12.0)).show(ctx, |ui| {
            ui.set_width(204.0);
            ui.label(RichText::new("Game Info").color(CYAN).strong());
            ui.label(RichText::new(self.game).color(Color32::WHITE));
            ui.add_space(12.0);
            ui.label(RichText::new("Press F8 to hide").color(MUTE).small());
        });
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0; 4] // transparent background
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.toggle.swap(false, Ordering::SeqCst) {
            self.visible = !self.visible;
            // Keep the window alive; when hidden it is empty and clicks pass through to the game
            ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(!self.visible));
            if self.visible {
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }

        self.scan_games();

        if self.visible {
            self.draw_shape(ctx);
            self.left_panel(ctx);
            self.right_panel(ctx);
        }

        ctx.request_repaint_after(Duration::from_secs(3));
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Game Voice")
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_maximized(true),
        ..Default::default()
    };
    eframe::run_native("Game Voice", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
