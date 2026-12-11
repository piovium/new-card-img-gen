use crate::constants::FIGURE_DECOR;
use crate::gfx::text::LaidOutText;
use crate::gfx::{hex_color, rem, Canvas, FitMode};
use crate::model::{ParsedActionCard, PlayCost};
use crate::renderer::card_face::{paint_card_face, CardFaceSpec};
use crate::renderer::children::MeasuredChildren;
use crate::renderer::code_block::MeasuredCodeBlock;
use crate::renderer::cost::{paint_cost_group, CostKind};
use crate::renderer::shared::{DescriptionParent, RenderEnv};
use crate::renderer::tag::{layout_wrapped_tags, MeasuredTag, TagKind};
use tiny_skia::Transform;

pub struct MeasuredActionCard {
    card: ParsedActionCard,
    pub total_height: f32,
    info_height: f32,
    title_layout: LaidOutText,
    tags: Vec<(MeasuredTag, f32, f32)>,
    tags_height: f32,
    desc_layout: LaidOutText,
    children: Option<MeasuredChildren>,
    code_block: Option<MeasuredCodeBlock>,
    image_on_left: bool,
}

impl MeasuredActionCard {
    pub fn measure(
        env: &mut RenderEnv<'_>,
        card: &ParsedActionCard,
        image_on_left: bool,
    ) -> Self {
        let info_w = rem(65.5); // 1056px shrunk by 8px inside 1584px flex container (flex-shrink: 1)
        let min_h = rem(40.0); // 640px
        let pad_top = rem(2.0);
        let pad_x = rem(1.75);
        let pad_bottom = rem(1.125);
        let inner_w = info_w - pad_x * 2.0;

        let title_items = env.build_title_with_badges(
            &card.raw.name,
            card.raw.id,
            card.raw.since_version.as_deref(),
            hex_color("#716864"),
            -rem(0.15),
        );
        let title_layout = env.layout_rich(&title_items, 79.0, 1.0, Some(inner_w), false, true);

        let mut tag_list = Vec::new();
        if let Some(t) = MeasuredTag::measure(env, TagKind::CardType, &card.raw.entity_type) {
            tag_list.push(t);
        }
        for tag in &card.raw.tags {
            if let Some(t) = MeasuredTag::measure(env, TagKind::CardTag, tag) {
                tag_list.push(t);
            }
        }
        if matches!(
            card.raw.entity_type.as_str(),
            "GCG_CARD_SUMMON" | "GCG_CARD_ASSIST"
        )
            && let Some(si) = card.raw.shown_icon.as_deref()
                && let Some(t) = MeasuredTag::measure(env, TagKind::CardTag, si) {
                    tag_list.push(t);
                }

        let dims: Vec<(f32, f32)> = tag_list.iter().map(|t| (t.width, t.height)).collect();
        let mut tag_pos = vec![(0.0_f32, 0.0_f32); dims.len()];
        let tags_max_w = inner_w - rem(0.2);
        let tags_height = layout_wrapped_tags(tags_max_w, rem(1.0), dims, |i, px, py| {
            tag_pos[i] = (px, py);
        });
        let tags: Vec<_> = tag_list
            .into_iter()
            .zip(tag_pos)
            .map(|(t, (px, py))| (t, px, py))
            .collect();

        let desc_font_size = rem(2.5);
        let desc_items = env.description_to_rich_items(
            &card.parsed_description,
            desc_font_size,
            hex_color("#716864"),
            DescriptionParent::ActionCard,
        );
        let desc_layout = env.layout_rich(
            &desc_items,
            desc_font_size,
            1.5,
            Some(inner_w),
            env.is_cjk(),
            true,
        );

        let mut all_children = card.children.clone();
        if env.options.debug {
            all_children.extend(card.debug_children.clone());
        }
        let children = if !all_children.is_empty() {
            Some(MeasuredChildren::measure(env, &all_children, inner_w, true))
        } else {
            None
        };

        let code_block = MeasuredCodeBlock::measure(env, card.raw.id, inner_w);

        let mut content_h = pad_top
            + title_layout.height
            + rem(1.0)
            + tags_height
            + rem(1.0)
            + 2.0
            + rem(1.0)
            + desc_layout.height;
        if let Some(ref ch) = children {
            content_h += rem(0.6) + ch.total_height + rem(0.6);
        }
        if let Some(ref cb) = code_block {
            content_h += rem(1.0) + cb.height;
        }
        content_h += pad_bottom;

        let info_height = content_h.max(min_h);
        let total_height = info_height.max(rem(40.0));

        Self {
            card: card.clone(),
            total_height,
            info_height,
            title_layout,
            tags,
            tags_height,
            desc_layout,
            children,
            code_block,
            image_on_left,
        }
    }

    pub fn paint(&self, env: &mut RenderEnv<'_>, canvas: &mut Canvas, x: f32, y: f32) {
        let info_w = rem(65.5);
        let face_w = rem(31.5);
        let face_h = rem(40.0);

        let (info_x, face_x) = if self.image_on_left {
            // row-reverse: CardFace on left, info box on right
            (x + face_w + rem(0.5), x)
        } else {
            // row: info box on left (margin-left: 1.5rem), CardFace on right
            (x + rem(1.5), x + rem(1.5) + info_w + rem(1.5))
        };

        // 1. Info Box
        let radius = rem(1.8);
        canvas.fill_rounded_rect(
            info_x,
            y,
            info_w,
            self.info_height,
            radius,
            hex_color("#fefef4"),
        );
        if let Some(fig) = env.get_local(FIGURE_DECOR) {
            let fw = rem(17.75);
            let fh = fw * (fig.height() as f32 / fig.width().max(1) as f32);
            canvas.draw_pixmap_rect(
                &fig,
                info_x + info_w - fw,
                y,
                fw,
                fh,
                FitMode::Stretch,
                1.0,
                Transform::identity(),
                None,
            );
        }
        canvas.stroke_rounded_rect(
            info_x,
            y,
            info_w,
            self.info_height,
            radius,
            1.0,
            hex_color("#b4967e"),
        );

        let pad_top = rem(2.0);
        let pad_x = rem(1.75);
        let inner_x = info_x + pad_x;
        let inner_w = info_w - pad_x * 2.0;

        let title_y = y + pad_top;
        env.text.paint(canvas, &self.title_layout, inner_x, title_y);

        let tags_x = inner_x + rem(0.2);
        let tags_y = title_y + self.title_layout.height + rem(1.0);
        for (t, px, py) in &self.tags {
            t.paint(env, canvas, tags_x + px, tags_y + py);
        }

        let dashed_y = tags_y + self.tags_height + rem(1.0);
        canvas.draw_dashed_line(inner_x, dashed_y, inner_w, 2.0, hex_color("#e6e1d4"));

        let desc_y = dashed_y + 2.0 + rem(1.0);
        env.text.paint(canvas, &self.desc_layout, inner_x, desc_y);

        let mut cur_y = desc_y + self.desc_layout.height;
        if let Some(ref ch) = self.children {
            cur_y += rem(0.6);
            ch.paint(env, canvas, inner_x, cur_y);
            cur_y += ch.total_height + rem(0.6);
        }
        if let Some(ref cb) = self.code_block {
            cur_y += rem(1.0);
            cb.paint(env, canvas, inner_x, cur_y);
        }

        // 2. CardFace + Cost
        let is_legend = self.card.raw.tags.iter().any(|t| t == "GCG_TAG_LEGEND");
        let cf_spec = CardFaceSpec {
            container_height: face_h,
            card_face: self.card.raw.card_face.as_deref(),
            card_face_url: self.card.raw.card_face_url.as_deref(),
            name: &self.card.raw.name,
            is_legend,
        };
        let costs: Vec<PlayCost> = if self.card.raw.play_cost.is_empty() {
            vec![PlayCost {
                cost_type: "GCG_COST_DICE_SAME".to_string(),
                count: 0,
            }]
        } else if self.card.raw.play_cost.len() == 1
            && self.card.raw.play_cost[0].cost_type == "GCG_COST_LEGEND"
        {
            vec![
                PlayCost {
                    cost_type: "GCG_COST_DICE_SAME".to_string(),
                    count: 0,
                },
                self.card.raw.play_cost[0].clone(),
            ]
        } else {
            self.card.raw.play_cost.clone()
        };

        paint_card_face(
            env,
            canvas,
            face_x,
            y,
            &cf_spec,
            |env, canvas, local_tf, card_w, _card_h| {
                paint_cost_group(
                    env,
                    canvas,
                    CostKind::ActionCard,
                    &costs,
                    false,
                    0.0,
                    0.0,
                    card_w,
                    local_tf,
                );
            },
        );
    }
}
