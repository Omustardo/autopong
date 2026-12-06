use egui::{Color32, Pos2, Rect, Stroke, Vec2};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

#[derive(Clone)]
pub struct PongGame {
    pub ball_pos: Pos2,
    pub ball_vel: Vec2,
    pub left_paddle_y: f32,
    pub right_paddle_y: f32,
    rng: Option<StdRng>,
}

const PADDLE_SPEED: f32 = 0.5; // Rel. speed per second
const BALL_SPEED: f32 = 0.8;

impl Default for PongGame {
    fn default() -> Self {
        let mut game = Self {
            ball_pos: Pos2::new(0.5, 0.5),
            ball_vel: Vec2::ZERO,
            left_paddle_y: 0.5,
            right_paddle_y: 0.5,
            rng: None,
        };
        game.reset();
        game
    }
}

impl PongGame {
    pub fn new() -> Self {
        Self::default()
    }

    fn ensure_rng(&mut self) -> &mut StdRng {
        if self.rng.is_none() {
            self.rng = Some(StdRng::from_os_rng());
        }
        self.rng.as_mut().unwrap()
    }

    fn reset(&mut self) {
        let (angle, direction) = {
            let rng = self.ensure_rng();
            (
                rng.random_range(-std::f32::consts::FRAC_PI_4..std::f32::consts::FRAC_PI_4),
                if rng.random_bool(0.5) { 1.0 } else { -1.0 },
            )
        };
        self.ball_pos = Pos2::new(0.5, 0.5);
        // Paddles will move back to center slowly in update()

        // Increase speed a bit over time? Not necessary for screensaver
        self.ball_vel = Vec2::new(angle.cos() * direction, angle.sin()) * BALL_SPEED;
    }

    pub fn update(&mut self, delta_time: f32) {
        let target_y = self.ball_pos.y;

        // Move left paddle
        let left_target = if self.ball_vel.x < 0.0 { target_y } else { 0.5 };
        let diff = left_target - self.left_paddle_y;
        let max_move = PADDLE_SPEED * delta_time;
        let move_dist = diff.clamp(-max_move, max_move);
        self.left_paddle_y += move_dist;

        // Move right paddle
        let right_target = if self.ball_vel.x > 0.0 { target_y } else { 0.5 };
        let diff = right_target - self.right_paddle_y;
        let max_move = PADDLE_SPEED * delta_time;
        let move_dist = diff.clamp(-max_move, max_move);
        self.right_paddle_y += move_dist;

        let paddle_height_rel = 0.2;
        let half_paddle_height = paddle_height_rel / 2.0;
        self.left_paddle_y = self.left_paddle_y.clamp(half_paddle_height, 1.0 - half_paddle_height);
        self.right_paddle_y = self.right_paddle_y.clamp(half_paddle_height, 1.0 - half_paddle_height);

        self.ball_pos += self.ball_vel * delta_time;

        if self.ball_pos.y <= 0.0 {
            self.ball_pos.y = 0.0;
            self.ball_vel.y = self.ball_vel.y.abs();
        } else if self.ball_pos.y >= 1.0 {
            self.ball_pos.y = 1.0;
            self.ball_vel.y = -self.ball_vel.y.abs();
        }

        let paddle_x_offset = 0.05;
        let paddle_height_rel = 0.2;

        // Left paddle hit
        if self.ball_pos.x <= paddle_x_offset && self.ball_pos.x > paddle_x_offset - 0.05 && self.ball_vel.x < 0.0 {
            if (self.ball_pos.y - self.left_paddle_y).abs() < paddle_height_rel / 2.0 {
                self.ball_pos.x = paddle_x_offset;
                self.ball_vel.x = self.ball_vel.x.abs();
                self.ball_vel.y += self.ensure_rng().random_range(-0.2..0.2);
            }
        }

        // Right paddle hit
        if self.ball_pos.x >= 1.0 - paddle_x_offset
            && self.ball_pos.x < 1.0 - paddle_x_offset + 0.05
            && self.ball_vel.x > 0.0
        {
            if (self.ball_pos.y - self.right_paddle_y).abs() < paddle_height_rel / 2.0 {
                self.ball_pos.x = 1.0 - paddle_x_offset;
                self.ball_vel.x = -self.ball_vel.x.abs();
                self.ball_vel.y += self.ensure_rng().random_range(-0.2..0.2);
            }
        }

        if self.ball_pos.x < 0.0 || self.ball_pos.x > 1.0 {
            self.reset();
        }
    }

    pub fn render(&self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter_at(rect).with_clip_rect(rect);
        let center_x = rect.center().x;

        // Background
        painter.rect_filled(rect, 0.0, Color32::BLACK);

        // Dashed center line
        let dash_length = 8.0;
        let gap_length = 8.0;
        let num_dashes = (rect.height() / (dash_length + gap_length)) as i32;
        for i in 0..num_dashes {
            let y_start = rect.top() + (i as f32) * (dash_length + gap_length) + gap_length / 2.0;
            let y_end = y_start + dash_length;
            painter.line_segment(
                [Pos2::new(center_x, y_start), Pos2::new(center_x, y_end)],
                Stroke::new(2.0, Color32::from_gray(150)),
            );
        }

        let paddle_height = rect.height() * 0.2;
        let paddle_width = 6.0;
        let paddle_x_offset = rect.width() * 0.05;

        // Left paddle
        let left_rect = Rect::from_center_size(
            Pos2::new(
                rect.left() + paddle_x_offset,
                rect.top() + self.left_paddle_y * rect.height(),
            ),
            Vec2::new(paddle_width, paddle_height),
        );
        painter.rect_filled(left_rect, 0.0, Color32::WHITE);

        // Right paddle
        let right_rect = Rect::from_center_size(
            Pos2::new(
                rect.right() - paddle_x_offset,
                rect.top() + self.right_paddle_y * rect.height(),
            ),
            Vec2::new(paddle_width, paddle_height),
        );
        painter.rect_filled(right_rect, 0.0, Color32::WHITE);

        // Ball
        let ball_radius = 4.0;
        let ball_pos = Pos2::new(
            rect.left() + self.ball_pos.x * rect.width(),
            rect.top() + self.ball_pos.y * rect.height(),
        );
        painter.rect_filled(
            Rect::from_center_size(ball_pos, Vec2::new(ball_radius * 2.0, ball_radius * 2.0)),
            0.0,
            Color32::WHITE,
        );
    }
}
