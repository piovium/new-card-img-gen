use crate::constants::{dice_image_path, READONLY_MARK};
use crate::gfx::{hex_color, rem, Canvas, FitMode};
use crate::model::PlayCost;
use crate::renderer::shared::RenderEnv;
use tiny_skia::{Color, Transform};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CostKind {
    Skill,
    Keyword,
    ActionCard,
}

pub fn paint_cost_group(
    env: &mut RenderEnv<'_>,
    canvas: &mut Canvas,
    kind: CostKind,
    costs: &[PlayCost],
    readonly: bool,
    group_origin_x: f32,
    group_origin_y: f32,
    container_right_x: f32,
    transform: Transform,
) {
    if costs.is_empty() {
        return;
    }
    let stroke_color = hex_color("#4c443a");
    let fill_color = Color::WHITE;

    match kind {
        CostKind::ActionCard => {
            // Vertical column at left: 0, top: 0 of front card; each cost shifted (-30%, -15%)
            let dice_size = rem(9.0); // 144px
            let margin_bottom = rem(-1.0); // -16px
            let step_y = dice_size + margin_bottom; // 128px
            let font_size = rem(4.43);
            let stroke_w = 6.0_f32;

            for (i, c) in costs.iter().enumerate() {
                let cx = group_origin_x - dice_size * 0.30;
                let cy = group_origin_y + i as f32 * step_y - dice_size * 0.15;
                if let Some(rel) = dice_image_path(&c.cost_type)
                    && let Some(pm) = env.get_local(&rel) {
                        canvas.draw_pixmap_rect(
                            &pm,
                            cx,
                            cy - dice_size * 0.08,
                            dice_size,
                            dice_size,
                            FitMode::Contain,
                            1.0,
                            transform,
                            None,
                        );
                    }
                if c.cost_type != "GCG_COST_LEGEND" {
                    // Render centered stroked number into transformed canvas
                    // Since Cost on ActionCard sits inside rotated CardFace (-2.5deg), draw into a small local buffer and composite!
                    let buf_s = (dice_size * 1.4).ceil() as u32;
                    let mut tmp = Canvas::new(buf_s, buf_s);
                    let half = buf_s as f32 * 0.5;
                    env.text.draw_stroked_text_centered(
                        &mut tmp,
                        &c.count.to_string(),
                        font_size,
                        half,
                        half,
                        fill_color,
                        stroke_color,
                        stroke_w,
                    );
                    let paint = tiny_skia::PixmapPaint {
                        quality: tiny_skia::FilterQuality::Bilinear,
                        ..Default::default()
                    };
                    let tf = transform.pre_translate(
                        cx + dice_size * 0.5 - half,
                        cy + dice_size * 0.5 - half,
                    );
                    canvas
                        .pixmap
                        .draw_pixmap(0, 0, tmp.pixmap.as_ref(), &paint, tf, None);
                }
            }
        }
        CostKind::Skill | CostKind::Keyword => {
            // Horizontal row positioned at top: 1.15rem, right: 1.9rem
            let dice_size = rem(5.5); // 88px
            let margin_x = rem(-0.25); // -4px each side
            let cell_w = dice_size + margin_x * 2.0; // 80px
            let total_w = costs.len() as f32 * cell_w;
            let start_x = container_right_x - rem(1.9) - total_w;
            let top_y = group_origin_y + rem(1.15);
            let font_size = rem(2.68);
            let stroke_w = 3.0_f32;

            for (i, c) in costs.iter().enumerate() {
                let cell_x = start_x + i as f32 * cell_w;
                let dice_x = cell_x + margin_x;
                let dice_y = top_y + rem(-0.12);
                if let Some(rel) = dice_image_path(&c.cost_type)
                    && let Some(pm) = env.get_local(&rel) {
                        canvas.draw_pixmap_rect(
                            &pm,
                            dice_x,
                            dice_y,
                            dice_size,
                            dice_size,
                            FitMode::Contain,
                            1.0,
                            transform,
                            None,
                        );
                    }
                if c.cost_type != "GCG_COST_LEGEND" {
                    env.text.draw_stroked_text_centered(
                        canvas,
                        &c.count.to_string(),
                        font_size,
                        cell_x + cell_w * 0.5,
                        top_y + dice_size * 0.5,
                        fill_color,
                        stroke_color,
                        stroke_w,
                    );
                }
                if readonly
                    && let Some(rm) = env.get_local(READONLY_MARK) {
                        let mark_s = rem(2.4);
                        let mx = cell_x + cell_w - mark_s + rem(0.6);
                        let my = top_y + dice_size - mark_s - rem(0.2);
                        canvas.draw_pixmap_rect(
                            &rm,
                            mx,
                            my,
                            mark_s,
                            mark_s,
                            FitMode::Contain,
                            1.0,
                            transform,
                            None,
                        );
                    }
            }
        }
    }
}
