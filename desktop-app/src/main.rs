#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{collections::HashSet, fs::File, io::Read, path::Path, process::Command, time::Duration};

use eframe::egui::{self, Align2, Color32, FontId, Id, Pos2, Rect, RichText, Sense, Stroke, Vec2};

const MAX_PREVIEW_BYTES: usize = 64 * 1024;
const MAX_PREVIEW_LINES: usize = 5;
const MAX_LINE_CHARS: usize = 160;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Action {
    GitHub,
    VsCode,
    Antigravity,
    Claude,
    GitHubCopilot,
    CopilotCli,
}

struct Launcher {
    action: Action,
    id: &'static str,
    initials: &'static str,
    label: &'static str,
    description: &'static str,
}

const LAUNCHERS: [Launcher; 6] = [
    Launcher {
        action: Action::GitHub,
        id: "github",
        initials: "GH",
        label: "GitHub",
        description: "Mở github.com",
    },
    Launcher {
        action: Action::VsCode,
        id: "vscode",
        initials: "VS",
        label: "VS Code",
        description: "Mở VS Code hoặc trang tải xuống",
    },
    Launcher {
        action: Action::Antigravity,
        id: "antigravity",
        initials: "AG",
        label: "Antigravity",
        description: "Mở Antigravity hoặc trang chủ",
    },
    Launcher {
        action: Action::Claude,
        id: "claude",
        initials: "CL",
        label: "Claude",
        description: "Mở claude.ai",
    },
    Launcher {
        action: Action::GitHubCopilot,
        id: "copilot",
        initials: "CP",
        label: "Copilot",
        description: "Mở GitHub Copilot",
    },
    Launcher {
        action: Action::CopilotCli,
        id: "copilot-cli",
        initials: ">_",
        label: "Copilot CLI",
        description: "Mở GitHub Copilot CLI trong Windows Terminal",
    },
];

#[derive(Default)]
struct NotePreview {
    name: String,
    text: String,
}

struct DeskApp {
    started_at: std::time::Instant,
    launched: HashSet<Action>,
    note: Option<NotePreview>,
    status: Option<String>,
    note_target: Rect,
    dock_target: Rect,
}

impl DeskApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals = egui::Visuals::dark();
        style.visuals.override_text_color = Some(Color32::from_rgb(233, 239, 249));
        style.visuals.widgets.noninteractive.bg_fill =
            Color32::from_rgba_unmultiplied(255, 255, 255, 18);
        style.visuals.widgets.noninteractive.bg_stroke =
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 24));
        cc.egui_ctx.set_style(style);

        Self {
            started_at: std::time::Instant::now(),
            launched: HashSet::new(),
            note: None,
            status: None,
            note_target: Rect::NOTHING,
            dock_target: Rect::NOTHING,
        }
    }

    fn open_web(&mut self, action: Action, url: &str) {
        match webbrowser::open(url) {
            Ok(()) => self.mark_launched(action, format!("Đã mở {url}")),
            Err(error) => {
                self.status = Some(format!("Không mở được liên kết {url}: {error}"));
            }
        }
    }

    fn launch(&mut self, action: Action) {
        match action {
            Action::GitHub => self.open_web(action, "https://github.com"),
            Action::VsCode => match Command::new("code").spawn() {
                Ok(_) => self.mark_launched(action, "Đã mở VS Code".to_owned()),
                Err(_) => self.open_web(action, "https://code.visualstudio.com"),
            },
            Action::Antigravity => match Command::new("antigravity").spawn() {
                Ok(_) => self.mark_launched(action, "Đã mở Antigravity".to_owned()),
                Err(_) => self.open_web(action, "https://antigravity.google"),
            },
            Action::Claude => self.open_web(action, "https://claude.ai"),
            Action::GitHubCopilot => self.open_web(action, "https://github.com/features/copilot"),
            Action::CopilotCli => match Command::new("wt.exe").args(["new-tab", "copilot"]).spawn()
            {
                Ok(_) => self.mark_launched(
                    action,
                    "Đã mở Copilot CLI trong Windows Terminal".to_owned(),
                ),
                Err(error) => {
                    self.status = Some(format!(
                        "Không mở được Windows Terminal: {error}. Cài Windows Terminal và GitHub Copilot CLI để dùng lối tắt này."
                    ));
                }
            },
        }
    }

    fn mark_launched(&mut self, action: Action, message: String) {
        self.launched.insert(action);
        self.status = Some(message);
    }

    fn handle_file_drops(&mut self, ctx: &egui::Context) {
        let dropped_files = ctx.input(|input| input.raw.dropped_files.clone());
        if dropped_files.is_empty() {
            return;
        }

        let pointer = ctx.input(|input| input.pointer.hover_pos());
        let inside_target = pointer
            .map(|position| {
                self.note_target.contains(position) || self.dock_target.contains(position)
            })
            .unwrap_or(false);
        if !inside_target {
            self.status = Some("Hãy thả tệp .txt lên vùng ghi chú hoặc dock.".to_owned());
            return;
        }

        for dropped in dropped_files {
            let path = dropped.path;
            let is_text = path
                .as_deref()
                .and_then(Path::extension)
                .and_then(|extension| extension.to_str())
                .map(|extension| extension.eq_ignore_ascii_case("txt"))
                .unwrap_or_else(|| {
                    Path::new(&dropped.name)
                        .extension()
                        .and_then(|extension| extension.to_str())
                        .map(|extension| extension.eq_ignore_ascii_case("txt"))
                        .unwrap_or(false)
                });
            if !is_text {
                self.status = Some("Chỉ hỗ trợ tệp .txt.".to_owned());
                continue;
            }

            let result = if let Some(path) = path {
                read_text_preview(&path).map(|text| {
                    let name = path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or("Ghi chú")
                        .to_owned();
                    (name, text)
                })
            } else if let Some(bytes) = dropped.bytes {
                preview_from_bytes(&bytes).map(|text| (dropped.name, text))
            } else {
                Err("Không đọc được nội dung tệp vừa thả.".to_owned())
            };

            match result {
                Ok((name, text)) => {
                    self.note = Some(NotePreview { name, text });
                    self.status = Some("Đã đọc bản xem trước có giới hạn.".to_owned());
                }
                Err(error) => self.status = Some(error),
            }
        }
    }

    fn draw_wallpaper(&self, ui: &egui::Ui) {
        let rect = ui.max_rect();
        let painter = ui.painter();
        painter.rect_filled(rect, 0.0, Color32::from_rgb(12, 17, 31));

        let time = self.started_at.elapsed().as_secs_f32();
        let left_glow = Pos2::new(
            rect.left() + rect.width() * (0.25 + time.sin() * 0.035),
            rect.top() + rect.height() * 0.22,
        );
        let right_glow = Pos2::new(
            rect.left() + rect.width() * (0.79 + (time * 0.7).cos() * 0.04),
            rect.top() + rect.height() * 0.56,
        );

        for layer in (1..=7).rev() {
            let radius = 30.0 + layer as f32 * 25.0;
            let alpha = 2 + (8 - layer) as u8 * 2;
            painter.circle_filled(
                left_glow,
                radius,
                Color32::from_rgba_unmultiplied(78, 105, 255, alpha),
            );
            painter.circle_filled(
                right_glow,
                radius * 0.9,
                Color32::from_rgba_unmultiplied(32, 199, 183, alpha),
            );
        }
    }

    fn draw_dock(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) -> Rect {
        let available = ui.available_rect_before_wrap();
        let width = (available.width() - 28.0).min(660.0).max(500.0);
        let dock_rect = Rect::from_center_size(
            Pos2::new(available.center().x, available.bottom() - 48.0),
            Vec2::new(width, 88.0),
        );
        let painter = ui.painter();
        painter.rect_filled(
            dock_rect,
            20.0,
            Color32::from_rgba_unmultiplied(20, 27, 44, 215),
        );
        painter.rect_stroke(
            dock_rect,
            20.0,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 32)),
            egui::StrokeKind::Inside,
        );

        let pointer = ctx.input(|input| input.pointer.hover_pos());
        let slot_width = dock_rect.width() / LAUNCHERS.len() as f32;
        for (index, launcher) in LAUNCHERS.iter().enumerate() {
            let center = Pos2::new(
                dock_rect.left() + slot_width * (index as f32 + 0.5),
                dock_rect.top() + 34.0,
            );
            let influence = pointer
                .map(|position| (1.0 - (position.x - center.x).abs() / 92.0).clamp(0.0, 1.0))
                .unwrap_or(0.0);
            let icon_size = 44.0 + influence * 12.0;
            let click_area = Rect::from_center_size(
                Pos2::new(center.x, dock_rect.top() + 40.0),
                Vec2::new(slot_width, 78.0),
            );
            let response = ui.interact(click_area, Id::new(launcher.id), Sense::click());
            let icon_color = match launcher.action {
                Action::GitHub | Action::GitHubCopilot | Action::CopilotCli => {
                    Color32::from_rgb(81, 103, 210)
                }
                Action::VsCode => Color32::from_rgb(34, 139, 220),
                Action::Antigravity => Color32::from_rgb(156, 100, 224),
                Action::Claude => Color32::from_rgb(197, 122, 79),
            };
            let icon_center = Pos2::new(center.x, center.y - (icon_size - 44.0) * 0.28);
            let painter = ui.painter();
            painter.circle_filled(icon_center, icon_size / 2.0, icon_color);
            painter.text(
                icon_center,
                Align2::CENTER_CENTER,
                launcher.initials,
                FontId::proportional(13.0 + influence),
                Color32::WHITE,
            );
            painter.text(
                Pos2::new(center.x, dock_rect.top() + 69.0),
                Align2::CENTER_CENTER,
                launcher.label,
                FontId::proportional(10.5),
                Color32::from_rgb(207, 216, 233),
            );
            if self.launched.contains(&launcher.action) {
                painter.circle_filled(
                    Pos2::new(
                        icon_center.x + icon_size * 0.32,
                        icon_center.y + icon_size * 0.34,
                    ),
                    4.0,
                    Color32::from_rgb(81, 224, 153),
                );
            }
            if response.hovered() {
                response.clone().on_hover_text(launcher.description);
            }
            if response.clicked() {
                self.launch(launcher.action);
            }
        }

        dock_rect
    }

    fn draw_note_card(&mut self, ui: &mut egui::Ui) -> Rect {
        let response = ui.group(|ui| {
            ui.set_min_height(136.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("GHI CHÚ NHANH")
                        .small()
                        .strong()
                        .color(Color32::from_rgb(153, 183, 255)),
                );
                if let Some(note) = &self.note {
                    ui.label(RichText::new(&note.name).strong());
                    for line in note.text.lines().take(MAX_PREVIEW_LINES) {
                        ui.label(RichText::new(line).monospace().size(12.0));
                    }
                } else {
                    ui.add_space(10.0);
                    ui.label("Thả tệp .txt lên đây hoặc dock để xem vài dòng đầu.");
                    ui.label(
                        RichText::new("Giới hạn đọc 64 KiB · tối đa 5 dòng")
                            .weak()
                            .size(12.0),
                    );
                }
            });
        });
        response.response.rect
    }
}

impl eframe::App for DeskApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_file_drops(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                self.draw_wallpaper(ui);
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("uicuaminhtri")
                            .size(15.0)
                            .strong()
                            .color(Color32::from_rgb(190, 208, 255)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new("RUST DESKTOP · WINDOWS")
                                .small()
                                .color(Color32::from_rgb(149, 163, 187)),
                        );
                    });
                });
                ui.add_space(18.0);
                ui.label(
                    RichText::new("Chào bạn.")
                        .size(32.0)
                        .strong()
                        .color(Color32::WHITE),
                );
                ui.label(
                    RichText::new("Không gian gọn nhẹ cho công cụ và ý tưởng của bạn.")
                        .color(Color32::from_rgb(171, 184, 207)),
                );
                ui.add_space(18.0);

                ui.columns(2, |columns| {
                    columns[0].group(|ui| {
                        ui.set_min_height(136.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("AMBIENT")
                                    .small()
                                    .strong()
                                    .color(Color32::from_rgb(153, 183, 255)),
                            );
                            ui.add_space(8.0);
                            ui.label(RichText::new("Chuyển động dịu nhẹ").size(17.0).strong());
                            ui.label(
                                "Nền GPU chuyển sắc chậm, không phát video hay chạy vòng lặp bận.",
                            );
                        });
                    });
                    self.note_target = self.draw_note_card(&mut columns[1]);
                });

                if let Some(status) = &self.status {
                    ui.add_space(10.0);
                    ui.label(
                        RichText::new(status)
                            .small()
                            .color(Color32::from_rgb(179, 197, 225)),
                    );
                }

                ui.add_space(14.0);
                ui.label(
                    RichText::new("ỨNG DỤNG CỦA BẠN")
                        .small()
                        .strong()
                        .color(Color32::from_rgb(153, 183, 255)),
                );
                self.dock_target = self.draw_dock(ctx, ui);
            });

        ctx.request_repaint_after(Duration::from_millis(33));
    }
}

fn read_text_preview(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|error| format!("Không mở được tệp: {error}"))?;
    let mut bytes = Vec::new();
    file.by_ref()
        .take((MAX_PREVIEW_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("Không đọc được tệp: {error}"))?;
    preview_from_bytes(&bytes)
}

fn preview_from_bytes(bytes: &[u8]) -> Result<String, String> {
    if bytes.len() > MAX_PREVIEW_BYTES {
        return Err("Tệp vượt giới hạn xem trước 64 KiB.".to_owned());
    }

    let decoded = if let Some(content) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        decode_utf16(content, true)
    } else if let Some(content) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        decode_utf16(content, false)
    } else {
        String::from_utf8_lossy(bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes))
            .into_owned()
    };

    let lines: Vec<String> = decoded
        .lines()
        .take(MAX_PREVIEW_LINES)
        .map(truncate_line)
        .collect();
    if lines.is_empty() {
        Ok("Tệp văn bản trống.".to_owned())
    } else {
        Ok(lines.join("\n"))
    }
}

fn decode_utf16(bytes: &[u8], little_endian: bool) -> String {
    let mut units = Vec::with_capacity(bytes.len() / 2);
    for pair in bytes.chunks_exact(2) {
        units.push(if little_endian {
            u16::from_le_bytes([pair[0], pair[1]])
        } else {
            u16::from_be_bytes([pair[0], pair[1]])
        });
    }
    let mut decoded = String::from_utf16_lossy(&units);
    if bytes.len() % 2 != 0 {
        decoded.push('\u{FFFD}');
    }
    decoded
}

fn truncate_line(line: &str) -> String {
    let mut characters = line.chars();
    let mut clipped: String = characters.by_ref().take(MAX_LINE_CHARS).collect();
    if characters.next().is_some() {
        clipped.push_str("...");
    }
    clipped
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("uicuaminhtri Desktop")
            .with_inner_size([1000.0, 720.0])
            .with_min_inner_size([820.0, 620.0]),
        ..Default::default()
    };

    eframe::run_native(
        "uicuaminhtri Desktop",
        options,
        Box::new(|cc| Ok(Box::new(DeskApp::new(cc)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_rejects_files_over_the_byte_limit() {
        let bytes = vec![b'x'; MAX_PREVIEW_BYTES + 1];
        assert!(preview_from_bytes(&bytes).unwrap_err().contains("64 KiB"));
    }

    #[test]
    fn preview_decodes_utf16_little_endian_and_limits_lines() {
        let mut bytes = vec![0xFF, 0xFE];
        for unit in "one\ntwo\nthree\nfour\nfive\nsix".encode_utf16() {
            bytes.extend_from_slice(&unit.to_le_bytes());
        }

        assert_eq!(
            preview_from_bytes(&bytes).unwrap(),
            "one\ntwo\nthree\nfour\nfive"
        );
    }

    #[test]
    fn preview_replaces_invalid_utf8_and_clips_long_lines() {
        let mut bytes = vec![b'a'; MAX_LINE_CHARS + 4];
        bytes.extend_from_slice(&[0xFF, b'\n']);

        let preview = preview_from_bytes(&bytes).unwrap();
        let mut lines = preview.lines();
        assert_eq!(lines.next().unwrap().chars().count(), MAX_LINE_CHARS + 3);
        assert!(lines.next().unwrap().contains('\u{FFFD}'));
    }
}
