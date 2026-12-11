use crate::constants::{icon_source, type_tag_text, FIGURE_DECOR};
use crate::gfx::text::{LaidOutText, RichItem, TextAlign, TextOptions, TextSpan};
use crate::gfx::{hex_color, rem, Canvas, FitMode};
use crate::model::{ParsedChild, ParsedSkill};
use crate::renderer::children::MeasuredChildren;
use crate::renderer::code_block::MeasuredCodeBlock;
use crate::renderer::cost::{paint_cost_group, CostKind};
use crate::renderer::shared::{DescriptionParent, RenderEnv};
use tiny_skia::Transform;

pub struct MeasuredSkillBox {
    pub width: f32,
    pub height: f32,
    skill: ParsedSkill,
    type_layout: LaidOutText,
    type_box_w: f32,
    title_layout: LaidOutText,
    desc_layout: LaidOutText,
    children: Option<MeasuredChildren>,
    code_block: Option<MeasuredCodeBlock>,
}

impl MeasuredSkillBox {
    pub fn measure(env: &mut RenderEnv<'_>, skill: &ParsedSkill, max_width: f32) -> Self {
        let box_w = max_width - rem(3.0); // margin: 0 1.5rem
        let pad_top = rem(8.0);
        let pad_x = rem(1.75);
        let pad_bottom = rem(1.0);
        let inner_w = (box_w - pad_x * 2.0).max(100.0);

        let type_label = type_tag_text(env.options.language, &skill.raw.skill_type)
            .unwrap_or(&skill.raw.skill_type);
        let mut type_span = TextSpan::new(type_label, hex_color("#fefef4"));
        type_span.apply_lang_spacing = false;
        let type_layout = env.text.layout_rich(
            &[RichItem::Span(type_span)],
            &TextOptions {
                font_family: "HYWH".to_string(),
                font_size: rem(2.5),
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
        let type_box_w = type_layout.width + rem(1.8) * 2.0;

        let title_items = env.build_title_with_badges(
            &skill.raw.name,
            skill.raw.id,
            None,
            hex_color("#716a64"),
            -rem(0.15),
        );
        let title_w = (inner_w - rem(4.5) - rem(10.0)).max(80.0);
        let title_layout = env.layout_rich(&title_items, rem(3.0), 1.0, Some(title_w), false, true);

        let desc_font_size = rem(2.5);
        let desc_items = env.description_to_rich_items(
            &skill.parsed_description,
            desc_font_size,
            hex_color("#716864"),
            DescriptionParent::Skill,
        );
        let desc_layout =
            env.layout_rich(&desc_items, desc_font_size, 1.5, Some(inner_w), true, true);

        let children = if !skill.children.is_empty() {
            Some(MeasuredChildren::measure(env, &skill.children, inner_w, false))
        } else {
            None
        };
        let code_block = MeasuredCodeBlock::measure(env, skill.raw.id, inner_w);

        // .skill-title has margin-top: -2.6875rem, margin-bottom: -0.3125rem
        let title_start_offset = rem(-2.6875);
        let title_end_offset = title_start_offset + title_layout.height + rem(-0.3125);
        let mut cur_y = pad_top + title_end_offset + rem(1.0) + desc_layout.height;
        if let Some(ref ch) = children {
            cur_y += rem(0.6) + ch.total_height + rem(0.6);
        }
        if let Some(ref cb) = code_block {
            cur_y += rem(1.0) + cb.height;
        }
        let height = cur_y + pad_bottom;

        Self {
            width: box_w,
            height,
            skill: skill.clone(),
            type_layout,
            type_box_w,
            title_layout,
            desc_layout,
            children,
            code_block,
        }
    }

    pub fn paint(&self, env: &mut RenderEnv<'_>, canvas: &mut Canvas, container_x: f32, y: f32) {
        let x = container_x + rem(1.5);
        let radius = rem(1.8);
        canvas.fill_rounded_rect(x, y, self.width, self.height, radius, hex_color("#fefef4"));

        // .figure top-right background decor clipped to box
        if let Some(fig) = env.get_local(FIGURE_DECOR) {
            let fw = rem(17.75);
            let fh = fw * (fig.height() as f32 / fig.width().max(1) as f32);
            canvas.draw_pixmap_rect(
                &fig,
                x + self.width - fw,
                y,
                fw,
                fh,
                FitMode::Stretch,
                1.0,
                Transform::identity(),
                None,
            );
        }

        canvas.stroke_rounded_rect(x, y, self.width, self.height, radius, 1.0, hex_color("#b4967e"));

        // .skill-type top-left pill (border-radius: 1.8rem 0 1.8rem 0)
        let type_h = rem(4.0);
        canvas.fill_rounded_rect_radii(
            x - 1.0,
            y - 1.0,
            self.type_box_w,
            type_h,
            [radius, 0.0, radius, 0.0],
            hex_color("#b4967e"),
            Transform::identity(),
        );
        let tx = x - 1.0 + rem(1.8);
        let ty = y - 1.0 + (type_h - self.type_layout.height) * 0.5 + rem(0.25) * 0.5;
        env.text.paint(canvas, &self.type_layout, tx, ty);

        // .skill-cost-group top-right
        if !self.skill.raw.play_cost.is_empty() {
            paint_cost_group(
                env,
                canvas,
                CostKind::Skill,
                &self.skill.raw.play_cost,
                false,
                x,
                y,
                x + self.width,
                Transform::identity(),
            );
        }

        // .skill-icon (top: 68px, left: 25px, 75x75, #716864 mask)
        let icon_src = icon_source(
            None,
            self.skill.raw.icon.as_deref(),
            None,
            self.skill.raw.icon_url.as_deref(),
            Some(&self.skill.raw.skill_type),
            &self.skill.raw.name,
        );
        if let Some(pm) = env.get_source(&icon_src) {
            canvas.draw_alpha_mask_tinted(
                &pm,
                x + 25.0,
                y + 68.0,
                75.0,
                75.0,
                hex_color("#716864"),
                FitMode::Contain,
                Transform::identity(),
            );
        }

        let pad_top = rem(8.0);
        let pad_x = rem(1.75);
        let title_x = x + pad_x + rem(4.5);
        let title_y = y + pad_top + rem(-2.6875);
        env.text.paint(canvas, &self.title_layout, title_x, title_y);

        let desc_y = y + pad_top + rem(-2.6875) + self.title_layout.height + rem(-0.3125) + rem(1.0);
        env.text.paint(canvas, &self.desc_layout, x + pad_x, desc_y);

        let mut cur_y = desc_y + self.desc_layout.height;
        if let Some(ref ch) = self.children {
            cur_y += rem(0.6);
            ch.paint(env, canvas, x + pad_x, cur_y);
            cur_y += ch.total_height + rem(0.6);
        }
        if let Some(ref cb) = self.code_block {
            cur_y += rem(1.0);
            cb.paint(env, canvas, x + pad_x, cur_y);
        }
    }
}

pub struct MeasuredDebugBox {
    pub width: f32,
    pub height: f32,
    type_layout: LaidOutText,
    type_box_w: f32,
    children: MeasuredChildren,
}

impl MeasuredDebugBox {
    pub fn measure(env: &mut RenderEnv<'_>, children_list: &[ParsedChild], max_width: f32) -> Self {
        let box_w = max_width - rem(3.0);
        let pad_top = rem(5.0);
        let pad_x = rem(1.75);
        let pad_bottom = rem(1.0);
        let inner_w = (box_w - pad_x * 2.0).max(100.0);

        let mut type_span = TextSpan::new("DEBUG", hex_color("#fefef4"));
        type_span.apply_lang_spacing = false;
        let type_layout = env.text.layout_rich(
            &[RichItem::Span(type_span)],
            &TextOptions {
                font_family: "HYWH".to_string(),
                font_size: rem(2.5),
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
        let type_box_w = type_layout.width + rem(1.8) * 2.0;
        let children = MeasuredChildren::measure(env, children_list, inner_w, false);
        let height = pad_top + rem(0.6) + children.total_height + rem(0.6) + pad_bottom;
        Self {
            width: box_w,
            height,
            type_layout,
            type_box_w,
            children,
        }
    }

    pub fn paint(&self, env: &mut RenderEnv<'_>, canvas: &mut Canvas, container_x: f32, y: f32) {
        let x = container_x + rem(1.5);
        let radius = rem(1.8);
        canvas.fill_rounded_rect(x, y, self.width, self.height, radius, hex_color("#fefef4"));
        if let Some(fig) = env.get_local(FIGURE_DECOR) {
            let fw = rem(17.75);
            let fh = fw * (fig.height() as f32 / fig.width().max(1) as f32);
            canvas.draw_pixmap_rect(
                &fig,
                x + self.width - fw,
                y,
                fw,
                fh,
                FitMode::Stretch,
                1.0,
                Transform::identity(),
                None,
            );
        }
        canvas.stroke_rounded_rect(x, y, self.width, self.height, radius, 1.0, hex_color("#b4967e"));

        let type_h = rem(4.0);
        canvas.fill_rounded_rect_radii(
            x - 1.0,
            y - 1.0,
            self.type_box_w,
            type_h,
            [radius, 0.0, radius, 0.0],
            hex_color("#b4967e"),
            Transform::identity(),
        );
        let tx = x - 1.0 + rem(1.8);
        let ty = y - 1.0 + (type_h - self.type_layout.height) * 0.5 + rem(0.25) * 0.5;
        env.text.paint(canvas, &self.type_layout, tx, ty);

        self.children
            .paint(env, canvas, x + rem(1.75), y + rem(5.0) + rem(0.6));
    }
}
