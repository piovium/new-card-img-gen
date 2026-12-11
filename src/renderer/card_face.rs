use crate::constants::{card_face_source, CARD_LEGEND_FRAME, CARD_NORMAL_FRAME};
use crate::gfx::blur::draw_rounded_box_shadow;
use crate::gfx::canvas::brightness_pixmap;
use crate::gfx::{hex_color, rem, Canvas, FitMode};
use crate::model::ImageSource;
use crate::renderer::shared::RenderEnv;
use tiny_skia::{Color, Transform};

pub struct CardFaceSpec<'a> {
    pub container_height: f32,
    pub card_face: Option<&'a str>,
    pub card_face_url: Option<&'a str>,
    pub name: &'a str,
    pub is_legend: bool,
}

/// Draws the dual rotated card back + card face and invokes `paint_front_overlay(env, canvas, front_transform, card_w, card_h)`
/// in the front card's local rotated coordinate system (`0..card_w`, `0..card_h`).
pub fn paint_card_face<F>(
    env: &mut RenderEnv<'_>,
    canvas: &mut Canvas,
    origin_x: f32,
    origin_y: f32,
    spec: &CardFaceSpec<'_>,
    paint_front_overlay: F,
) where
    F: FnOnce(&mut RenderEnv<'_>, &mut Canvas, Transform, f32, f32),
{
    let h_cont = spec.container_height;
    let card_w = 0.55 * h_cont;
    let card_h = card_w * 12.0 / 7.0;
    let radius = rem(1.5);

    // 1. Card back: translate(0.1637*H, 0.0274*H) rotate(4.2deg)
    let back_x = origin_x + 0.1637 * h_cont;
    let back_y = origin_y + 0.0274 * h_cont;
    let back_tf = Transform::from_rotate_at(4.2, back_x + card_w * 0.5, back_y + card_h * 0.5);

    draw_rounded_box_shadow(
        canvas,
        back_x + 1.0,
        back_y + 2.0,
        card_w - 2.0,
        card_h - 4.0,
        radius,
        8.0,
        8.0,
        15.0,
        Color::from_rgba8(0, 0, 0, (0.4 * 255.0) as u8),
        back_tf,
    );

    let cardback_rel = format!("assets/cardbacks/{}.png", env.options.cardback_image);
    if let Some(cb) = env.get_local(&cardback_rel) {
        canvas.draw_pixmap_rounded_clipped(
            &cb,
            back_x + 1.0,
            back_y + 2.0,
            card_w - 2.0,
            card_h - 4.0,
            radius,
            FitMode::Cover,
            1.0,
            back_tf,
        );
    }
    if let Some(frame) = env.get_local(CARD_NORMAL_FRAME) {
        let darkened = brightness_pixmap(&frame, 0.95);
        canvas.draw_pixmap_rect(
            &darkened,
            back_x,
            back_y,
            card_w,
            card_h,
            FitMode::Stretch,
            1.0,
            back_tf,
            None,
        );
    }

    // 2. Card face: translate(0.0627*H, 0.0281*H) rotate(-2.5deg)
    let front_x = origin_x + 0.0627 * h_cont;
    let front_y = origin_y + 0.0281 * h_cont;
    let front_tf = Transform::from_rotate_at(-2.5, front_x + card_w * 0.5, front_y + card_h * 0.5);

    draw_rounded_box_shadow(
        canvas,
        front_x + 1.0,
        front_y + 2.0,
        card_w - 2.0,
        card_h - 4.0,
        radius,
        8.0,
        8.0,
        21.0,
        Color::from_rgba8(0, 0, 0, (0.6 * 255.0) as u8),
        front_tf,
    );

    canvas.fill_rounded_rect_radii(
        front_x + 1.0,
        front_y + 2.0,
        card_w - 2.0,
        card_h - 4.0,
        [radius; 4],
        hex_color("#cbc0a6"),
        front_tf,
    );

    let cf_src: ImageSource = card_face_source(spec.card_face, spec.card_face_url, spec.name);
    if let Some(face) = env.get_source(&cf_src) {
        canvas.draw_pixmap_rounded_clipped(
            &face,
            front_x + 1.0,
            front_y + 2.0,
            card_w - 2.0,
            card_h - 4.0,
            radius,
            FitMode::Cover,
            1.0,
            front_tf,
        );
    }

    let frame_rel = if spec.is_legend {
        CARD_LEGEND_FRAME
    } else {
        CARD_NORMAL_FRAME
    };
    if let Some(frame) = env.get_local(frame_rel) {
        canvas.draw_pixmap_rect(
            &frame,
            front_x,
            front_y,
            card_w,
            card_h,
            FitMode::Stretch,
            1.0,
            front_tf,
            None,
        );
    }

    let local_tf = front_tf.pre_translate(front_x, front_y);
    paint_front_overlay(env, canvas, local_tf, card_w, card_h);
}
