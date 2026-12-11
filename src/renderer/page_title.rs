use crate::constants::PAGE_TITLE_ICON;
use crate::gfx::text::LaidOutText;
use crate::gfx::{hex_color, rem, Canvas, FitMode};
use crate::renderer::shared::RenderEnv;
use tiny_skia::{Color, GradientStop, Transform};

pub struct MeasuredPageTitle {
    pub height: f32,
    text_layout: LaidOutText,
}

impl MeasuredPageTitle {
    pub fn measure(env: &mut RenderEnv<'_>, text: &str) -> Self {
        let text_layout = env.layout_text_simple(
            text,
            rem(5.0),
            1.1,
            hex_color("#aa8d76"),
            None,
            false,
            true,
        );
        Self {
            height: rem(12.0), // 192px
            text_layout,
        }
    }

    pub fn paint(&self, env: &mut RenderEnv<'_>, canvas: &mut Canvas, x: f32, y: f32) {
        let icon_s = rem(12.0); // 192px
        if let Some(pm) = env.get_local(PAGE_TITLE_ICON) {
            canvas.draw_pixmap_rect(
                &pm,
                x,
                y,
                icon_s,
                icon_s,
                FitMode::Stretch,
                1.0,
                Transform::identity(),
                None,
            );
        }

        let bar_x = x + icon_s;
        let bar_w = self.text_layout.width;
        let stops = vec![
            GradientStop::new(0.0, Color::TRANSPARENT),
            GradientStop::new(0.176, Color::TRANSPARENT),
            GradientStop::new(0.18, hex_color("#ded3c3ff")),
            GradientStop::new(0.208, hex_color("#ded3c3ff")),
            GradientStop::new(0.212, hex_color("#f7f7ebbb")),
            GradientStop::new(0.794, hex_color("#f7f7ebbb")),
            GradientStop::new(0.80, hex_color("#ded3c3ff")),
            GradientStop::new(0.826, hex_color("#ded3c3ff")),
            GradientStop::new(0.831, Color::TRANSPARENT),
            GradientStop::new(1.0, Color::TRANSPARENT),
        ];
        canvas.draw_linear_gradient_v(bar_x, y, bar_w, icon_s, stops);
        env.text
            .paint(canvas, &self.text_layout, bar_x, y + rem(3.4));

        // Tail SVG (80x192)
        let tail_x = bar_x + bar_w;
        let pts = [
            (tail_x + 0.0, y + 37.2),
            (tail_x + 8.0, y + 37.2),
            (tail_x + 69.0, y + 96.0),
            (tail_x + 8.0, y + 156.0),
            (tail_x + 0.0, y + 156.0),
        ];
        canvas.draw_polyline_filled_and_stroked(
            &pts,
            hex_color("#f7f7ebbb"),
            hex_color("#ded3c3ff"),
            6.0,
            Transform::identity(),
        );
    }
}

pub fn paint_watermark(env: &mut RenderEnv<'_>, canvas: &mut Canvas, text: &str) {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return;
    }
    let tile_w = 856.0_f32;
    let tile_h = 428.0_f32;
    let mut tile = Canvas::new(tile_w as u32, tile_h as u32);
    let color = Color::from_rgba8(113, 104, 100, (0.03_f32 * 255.0).round() as u8);
    let tf = Transform::from_translate(428.0, 214.0).pre_rotate(-20.0);
    env.text.draw_simple_transformed(
        &mut tile,
        trimmed,
        "HYWH",
        170.0,
        rem(-1.0),
        color,
        true,
        tf,
    );

    let cw = canvas.width();
    let ch = canvas.height();
    let paint = tiny_skia::PixmapPaint::default();
    let mut y = 0.0_f32;
    while y < ch {
        let mut x = 0.0_f32;
        while x < cw {
            canvas.pixmap.draw_pixmap(
                x as i32,
                y as i32,
                tile.pixmap.as_ref(),
                &paint,
                Transform::identity(),
                None,
            );
            x += tile_w;
        }
        y += tile_h;
    }
}
