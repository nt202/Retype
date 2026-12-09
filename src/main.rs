use eframe::egui;
use std::process::Command;
use std::thread;
use std::time::Duration;

const MAX_CHARS: usize = 1000;
const WAIT_BEFORE_TYPING: Duration = Duration::from_secs(10);

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Retype")
            .with_inner_size([420.0, 300.0])
            .with_min_inner_size([340.0, 240.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Retype",
        options,
        Box::new(|cc| Ok(Box::new(RetypeApp::new(cc)))),
    )
}

struct RetypeApp {
    text: String,
    delay_ms: u64,
    focused_once: bool,
    started: bool,
}

impl RetypeApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // A slightly larger default font makes the tiny window easier to use.
        cc.egui_ctx.all_styles_mut(|style| {
            style.text_styles.insert(
                egui::TextStyle::Body,
                egui::FontId::new(15.0, egui::FontFamily::Proportional),
            );
        });

        Self {
            text: String::new(),
            delay_ms: 5,
            focused_once: false,
            started: false,
        }
    }

    fn start(&mut self, ctx: &egui::Context) {
        if self.text.trim().is_empty() {
            return;
        }
        let text = self.text.replace("\r\n", "\n").replace('\r', "\n");

        let delay_ms = self.delay_ms.clamp(1, 1000);
        self.started = true;

        // Get out of the user's way immediately. They have 10 seconds to click
        // the place where the text should be typed.
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));

        thread::spawn(move || {
            thread::sleep(WAIT_BEFORE_TYPING);
            let _ = type_text(&text, delay_ms);
            // No tray, no window, nothing left to interact with.
            std::process::exit(0);
        });
    }
}

impl eframe::App for RetypeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Retype");
            ui.add_space(4.0);

            ui.label("Вставь текст — он напечатается через 10 секунд:");
            ui.add_space(4.0);

            let response = ui.add(
                egui::TextEdit::multiline(&mut self.text)
                    .char_limit(MAX_CHARS)
                    .desired_rows(6)
                    .desired_width(f32::INFINITY)
                    .hint_text("Сюда..."),
            );

            if !self.focused_once {
                response.request_focus();
                self.focused_once = true;
            }

            // Belt and braces: char_limit already enforces this for pasted text.
            if self.text.chars().count() > MAX_CHARS {
                self.text = self.text.chars().take(MAX_CHARS).collect();
            }

            ui.horizontal(|ui| {
                ui.label(format!("{}/{}", self.text.chars().count(), MAX_CHARS));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label("Cmd+Enter — печатать");
                });
            });

            ui.add_space(6.0);
            ui.label("Задержка после каждого символа:");
            ui.add(egui::Slider::new(&mut self.delay_ms, 1..=1000).text("мс"));
            ui.add_space(6.0);

            let can_start = !self.text.trim().is_empty() && !self.started;
            let clicked = ui
                .add_enabled(
                    can_start,
                    egui::Button::new("Печатать через 10 секунд").min_size(egui::vec2(0.0, 32.0)),
                )
                .clicked();

            let shortcut = ui.input(|i| {
                i.modifiers.command && i.key_pressed(egui::Key::Enter) && can_start
            });

            if clicked || shortcut {
                self.start(&ctx);
            }
        });
    }
}

fn type_text(text: &str, delay_ms: u64) -> std::io::Result<()> {
    // Text is passed as an argument, so quotes, backslashes, etc. do not need
    // to be escaped. Newlines and tabs need explicit key codes.
    const SCRIPT: &str = r#"
on run argv
    set theText to item 1 of argv
    set theDelay to (item 2 of argv) as real

    tell application "System Events"
        repeat with ch in characters of theText
            set c to contents of ch
            if c is linefeed or c is return then
                key code 36
            else if c is tab then
                key code 48
            else
                keystroke c
            end if
            delay theDelay
        end repeat
    end tell
end run
"#;

    let delay_seconds = delay_ms as f64 / 1000.0;
    Command::new("osascript")
        .arg("-e")
        .arg(SCRIPT)
        .arg("--")
        .arg(text)
        .arg(format!("{delay_seconds:.4}"))
        .status()
        .map(|_| ())
}
