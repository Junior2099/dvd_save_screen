use eframe::egui::{self, Align2, Color32, CursorIcon, FontId, Pos2, Rect, Rounding, Stroke, Vec2};

const LOGO_SIZE: Vec2 = Vec2::new(180.0, 90.0);
const SPEED: f32 = 220.0; // pixels por segundo

const COLORS: [Color32; 6] = [
    Color32::from_rgb(255, 60, 60),
    Color32::from_rgb(60, 220, 90),
    Color32::from_rgb(70, 130, 255),
    Color32::from_rgb(255, 220, 60),
    Color32::from_rgb(230, 80, 230),
    Color32::from_rgb(60, 220, 230),
];

struct DvdApp {
    pos: Option<Pos2>,
    vel: Vec2,
    color_idx: usize,
    corner_hits: u32,
}

impl DvdApp {
    fn new() -> Self {
        Self {
            pos: None,
            vel: Vec2::new(SPEED, SPEED * 0.8),
            color_idx: 0,
            corner_hits: 0,
        }
    }

    fn next_color(&mut self) {
        self.color_idx = (self.color_idx + 1) % COLORS.len();
    }
}

impl eframe::App for DvdApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Sai com Esc ou Q
        if ctx.input(|i| i.key_pressed(egui::Key::Escape) || i.key_pressed(egui::Key::Q)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        ctx.set_cursor_icon(CursorIcon::None);
        let dt = ctx.input(|i| i.stable_dt).min(0.05);

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(Color32::BLACK))
            .show(ctx, |ui| {
                let screen: Rect = ui.max_rect();

                // Posição inicial: aleatória-ish, dentro da tela
                let mut pos = self.pos.unwrap_or_else(|| {
                    Pos2::new(
                        screen.min.x + (screen.width() - LOGO_SIZE.x) * 0.3,
                        screen.min.y + (screen.height() - LOGO_SIZE.y) * 0.4,
                    )
                });

                pos += self.vel * dt;

                let mut hit_x = false;
                let mut hit_y = false;

                if pos.x <= screen.min.x {
                    pos.x = screen.min.x;
                    self.vel.x = self.vel.x.abs();
                    hit_x = true;
                } else if pos.x + LOGO_SIZE.x >= screen.max.x {
                    pos.x = screen.max.x - LOGO_SIZE.x;
                    self.vel.x = -self.vel.x.abs();
                    hit_x = true;
                }

                if pos.y <= screen.min.y {
                    pos.y = screen.min.y;
                    self.vel.y = self.vel.y.abs();
                    hit_y = true;
                } else if pos.y + LOGO_SIZE.y >= screen.max.y {
                    pos.y = screen.max.y - LOGO_SIZE.y;
                    self.vel.y = -self.vel.y.abs();
                    hit_y = true;
                }

                if hit_x || hit_y {
                    self.next_color();
                }
                if hit_x && hit_y {
                    self.corner_hits += 1;
                }

                self.pos = Some(pos);

                // Desenha o logo
                let color = COLORS[self.color_idx];
                let painter = ui.painter();
                let rect = Rect::from_min_size(pos, LOGO_SIZE);

                painter.text(
                    Pos2::new(rect.center().x, rect.min.y + 38.0),
                    Align2::CENTER_CENTER,
                    "DVD",
                    FontId::proportional(64.0),
                    color,
                );

                let pill = Rect::from_center_size(
                    Pos2::new(rect.center().x, rect.max.y - 18.0),
                    Vec2::new(LOGO_SIZE.x, 30.0),
                );
                painter.rect_stroke(pill, Rounding::same(15.0), Stroke::new(3.0, color));
                painter.text(
                    pill.center(),
                    Align2::CENTER_CENTER,
                    "VIDEO",
                    FontId::proportional(18.0),
                    color,
                );

                // Contador de cantos discreto
                painter.text(
                    Pos2::new(screen.min.x + 12.0, screen.max.y - 12.0),
                    Align2::LEFT_BOTTOM,
                    format!("Cantos: {}", self.corner_hits),
                    FontId::monospace(14.0),
                    Color32::from_gray(80),
                );
            });

        ctx.request_repaint();
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_fullscreen(true)
            .with_title("DVD Screensaver"),
        ..Default::default()
    };

    eframe::run_native(
        "DVD Screensaver",
        options,
        Box::new(|_cc| Ok(Box::new(DvdApp::new()))),
    )
}
