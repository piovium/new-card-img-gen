use crate::gfx::text::{LaidOutText, RichItem, TextAlign, TextOptions, TextSpan};
use crate::gfx::{hex_color, rem, Canvas};
use crate::highlight::highlight_typescript;
use crate::renderer::shared::RenderEnv;

pub struct MeasuredCodeBlock {
    pub width: f32,
    pub height: f32,
    pub title_layout: LaidOutText,
    pub code_layout: LaidOutText,
}

impl MeasuredCodeBlock {
    pub fn measure(env: &mut RenderEnv<'_>, id: i64, max_width: f32) -> Option<Self> {
        if !env.options.debug {
            return None;
        }
        let entry = env.code_index.get(&id)?;
        if entry.code.trim().is_empty() {
            return None;
        }

        let pad_x = rem(1.25);
        let pad_top = rem(1.0);
        let pad_bottom = rem(1.2);
        let inner_w = (max_width - pad_x * 2.0).max(100.0);

        let title_layout = env.text.layout_rich(
            &[RichItem::Span(TextSpan::new("Code", hex_color("#8b949e")))],
            &TextOptions {
                font_family: "HYWH".to_string(),
                font_size: rem(2.0),
                line_height: 1.0,
                normal_line_height: false,
                max_width: Some(inner_w),
                justify: false,
                align: TextAlign::Start,
                is_cjk: env.is_cjk(),
                latin_word_spacing: false,
                overflow_wrap_anywhere: false,
            },
        );

        let spans = highlight_typescript(&entry.code);
        let items: Vec<RichItem> = spans
            .into_iter()
            .map(|sp| {
                let mut ts = TextSpan::new(sp.text, hex_color(sp.kind.hex_color()));
                ts.apply_lang_spacing = false;
                RichItem::Span(ts)
            })
            .collect();

        let code_layout = env.text.layout_rich(
            &items,
            &TextOptions {
                font_family: "monospace".to_string(),
                font_size: rem(2.0),
                line_height: 1.35,
                normal_line_height: false,
                max_width: Some(inner_w),
                justify: false,
                align: TextAlign::Start,
                is_cjk: false,
                latin_word_spacing: false,
                overflow_wrap_anywhere: true,
            },
        );

        let height = pad_top + title_layout.height + rem(0.65) + code_layout.height + pad_bottom;
        Some(Self {
            width: max_width,
            height,
            title_layout,
            code_layout,
        })
    }

    pub fn paint(&self, env: &mut RenderEnv<'_>, canvas: &mut Canvas, x: f32, y: f32) {
        let radius = rem(0.8);
        canvas.fill_rounded_rect(x, y, self.width, self.height, radius, hex_color("#0d1117"));
        canvas.stroke_rounded_rect(x, y, self.width, self.height, radius, 1.0, hex_color("#30363d"));

        let pad_x = rem(1.25);
        let pad_top = rem(1.0);
        env.text
            .paint(canvas, &self.title_layout, x + pad_x, y + pad_top);
        let code_y = y + pad_top + self.title_layout.height + rem(0.65);
        env.text.paint(canvas, &self.code_layout, x + pad_x, code_y);
    }
}
