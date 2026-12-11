use crate::constants::{debug_tag_text, tag_image_path, type_tag_text};
use crate::gfx::text::{LaidOutText, RichItem, TextAlign, TextOptions, TextSpan};
use crate::gfx::{hex_color, rem, Canvas, FitMode};
use crate::renderer::shared::RenderEnv;
use tiny_skia::{Color, Transform};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagKind {
    Character,
    CardType,
    CardTag,
    Debug,
}

pub struct MeasuredTag {
    pub width: f32,
    pub height: f32,
    pub bg_color: Color,
    pub fg_color: Color,
    pub icon_rel: Option<String>,
    pub is_element_image: bool,
    pub text_layout: LaidOutText,
}

impl MeasuredTag {
    pub fn measure(env: &mut RenderEnv<'_>, kind: TagKind, tag: &str) -> Option<Self> {
        let lang = env.options.language;
        let (actual_kind, label) = if let Some(txt) = type_tag_text(lang, tag) {
            (kind, txt)
        } else if env.options.debug {
            {
                let txt = debug_tag_text(lang, tag)?;
                (TagKind::Debug, txt)
            }
        } else {
            return None;
        };

        let (bg_color, fg_color) = match actual_kind {
            TagKind::Character => (hex_color("#b5977f"), hex_color("#fef7eb")),
            TagKind::CardType => (hex_color("#706f6f"), hex_color("#fefef4")),
            TagKind::CardTag => (hex_color("#4d6b91"), hex_color("#fefef4")),
            TagKind::Debug => (hex_color("#a1baca"), hex_color("#fefef4")),
        };

        let height = rem(4.0); // 64px
        let border = 3.0_f32;
        let inner_h = height; // border-box vs content-box in CSS: default content-box + 3px border -> wait Tailwind sets box-sizing: border-box globally!
        // In Tailwind v4 Preflight: `* { box-sizing: border-box; }` -> height: 4rem includes 6px border!
        let _ = inner_h;

        let is_element_image = tag.starts_with("GCG_TAG_ELEMENT_");
        let icon_rel = if actual_kind == TagKind::Debug {
            None
        } else {
            tag_image_path(tag)
        };

        let font_size = rem(2.5); // 40px
        let text_layout = env.text.layout_rich(
            &[RichItem::Span(TextSpan::new(label, fg_color))],
            &TextOptions {
                font_family: "HYWH".to_string(),
                font_size,
                line_height: 1.0,
                normal_line_height: false,
                max_width: None,
                justify: false,
                align: TextAlign::Start,
                is_cjk: env.is_cjk(),
                latin_word_spacing: true,
                overflow_wrap_anywhere: false,
            },
        );

        let circle_d = if icon_rel.is_some() {
            height - border * 2.0
        } else {
            0.0
        };
        let pad_x = rem(1.5);
        let width = border * 2.0 + circle_d + pad_x * 2.0 + text_layout.width;

        Some(Self {
            width,
            height,
            bg_color,
            fg_color,
            icon_rel,
            is_element_image,
            text_layout,
        })
    }

    pub fn paint(&self, env: &mut RenderEnv<'_>, canvas: &mut Canvas, x: f32, y: f32) {
        let r = self.height * 0.5;
        canvas.fill_rounded_rect(x, y, self.width, self.height, r, self.bg_color);

        let border = 3.0_f32;
        let mut cur_x = x + border;
        if let Some(ref rel) = self.icon_rel {
            let circle_d = self.height - border * 2.0;
            let cr = circle_d * 0.5;
            let cy = y + border;
            canvas.fill_rounded_rect(cur_x, cy, circle_d, circle_d, cr, self.fg_color);
            if let Some(pm) = env.get_local(rel) {
                if self.is_element_image {
                    let s = circle_d * 0.95;
                    let ix = cur_x + (circle_d - s) * 0.5;
                    let iy = cy + (circle_d - s) * 0.5;
                    canvas.draw_pixmap_rect(
                        &pm,
                        ix,
                        iy,
                        s,
                        s,
                        FitMode::Contain,
                        1.0,
                        Transform::identity(),
                        None,
                    );
                } else {
                    let s = circle_d * 0.90;
                    let ix = cur_x + (circle_d - s) * 0.5;
                    let iy = cy + (circle_d - s) * 0.5;
                    canvas.draw_alpha_mask_tinted(
                        &pm,
                        ix,
                        iy,
                        s,
                        s,
                        self.bg_color,
                        FitMode::Contain,
                        Transform::identity(),
                    );
                }
            }
            cur_x += circle_d;
        }

        let tx = cur_x + rem(1.5);
        let ty = y + (self.height - self.text_layout.height) * 0.5 + rem(0.15) * 0.5;
        env.text.paint(canvas, &self.text_layout, tx, ty);
    }
}

pub struct MeasuredKeywordTag {
    pub width: f32,
    pub height: f32,
    pub bg_color: Color,
    pub text_layout: LaidOutText,
}

impl MeasuredKeywordTag {
    pub fn measure(env: &mut RenderEnv<'_>, tag: &str) -> Option<Self> {
        let lang = env.options.language;
        let (is_debug, label) = if let Some(txt) = type_tag_text(lang, tag) {
            (false, txt)
        } else if env.options.debug {
            {
                let txt = debug_tag_text(lang, tag)?;
                (true, txt)
            }
        } else {
            return None;
        };

        let bg_color = if is_debug {
            hex_color("#a1baca")
        } else {
            hex_color("#cab5a1")
        };
        let fg_color = hex_color("#fefef4");
        let height = rem(2.5); // 40px
        let font_size = rem(2.0); // 32px
        let mut span = TextSpan::new(label, fg_color);
        span.apply_lang_spacing = false;
        let text_layout = env.text.layout_rich(
            &[RichItem::Span(span)],
            &TextOptions {
                font_family: "HYWH".to_string(),
                font_size,
                line_height: 1.0,
                normal_line_height: false,
                max_width: None,
                justify: false,
                align: TextAlign::Start,
                is_cjk: env.is_cjk(),
                latin_word_spacing: false,
                overflow_wrap_anywhere: false,
            },
        );
        let width = text_layout.width + rem(1.1) * 2.0;
        Some(Self {
            width,
            height,
            bg_color,
            text_layout,
        })
    }

    pub fn paint(&self, env: &mut RenderEnv<'_>, canvas: &mut Canvas, x: f32, y: f32) {
        canvas.fill_rounded_rect(x, y, self.width, self.height, rem(0.25), self.bg_color);
        let tx = x + rem(1.1);
        let ty = y + (self.height - self.text_layout.height) * 0.5 + rem(0.125) * 0.5;
        env.text.paint(canvas, &self.text_layout, tx, ty);
    }
}

pub fn layout_wrapped_tags<F>(
    max_width: f32,
    gap: f32,
    items: Vec<(f32, f32)>,
    mut on_place: F,
) -> f32
where
    F: FnMut(usize, f32, f32),
{
    if items.is_empty() {
        return 0.0;
    }
    let mut cur_x = 0.0_f32;
    let mut cur_y = 0.0_f32;
    let mut row_h = 0.0_f32;

    for (idx, (w, h)) in items.into_iter().enumerate() {
        if cur_x > 0.0 && cur_x + w > max_width {
            cur_x = 0.0;
            cur_y += row_h + gap;
            row_h = 0.0;
        }
        on_place(idx, cur_x, cur_y);
        cur_x += w + gap;
        row_h = row_h.max(h);
    }
    cur_y + row_h
}
