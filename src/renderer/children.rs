use crate::constants::{
    card_face_source, icon_source, is_cost_readonly_entity, KEYWORD_CARDBACK_BOTTOM,
    KEYWORD_CARDBACK_REPEAT, KEYWORD_CARD_FRAME,
};
use crate::gfx::text::{LaidOutText, RichItem, TextAlign, TextOptions, TextSpan};
use crate::gfx::{hex_color, rem, Canvas, FitMode};
use crate::model::{ParsedChild, PlayCost};
use crate::parser::has_display_cost;
use crate::renderer::code_block::MeasuredCodeBlock;
use crate::renderer::cost::{paint_cost_group, CostKind};
use crate::renderer::shared::{DescriptionParent, RenderEnv};
use crate::renderer::tag::{layout_wrapped_tags, MeasuredKeywordTag};
use tiny_skia::Transform;

enum TagOrBadge {
    Tag(MeasuredKeywordTag),
    Badge(LaidOutText, f32, f32),
}

impl TagOrBadge {
    fn dims(&self) -> (f32, f32) {
        match self {
            TagOrBadge::Tag(t) => (t.width, t.height),
            TagOrBadge::Badge(_, w, h) => (*w, *h),
        }
    }
}

struct MeasuredKeywordBox {
    child: ParsedChild,
    has_card_face: bool,
    has_icon: bool,
    icon_is_mask: bool,
    icon_src: Option<crate::model::ImageSource>,
    title_layout: LaidOutText,
    tags_and_badges: Vec<(TagOrBadge, f32, f32)>,
    tags_height: f32,
    cost_to_draw: Option<(Vec<PlayCost>, bool)>,
    desc_layout: LaidOutText,
    code_block: Option<MeasuredCodeBlock>,
    box_width: f32,
    total_height: f32,
}

pub struct MeasuredChildren {
    items: Vec<MeasuredKeywordBox>,
    pub total_height: f32,
}

impl MeasuredChildren {
    pub fn measure(
        env: &mut RenderEnv<'_>,
        children: &[ParsedChild],
        max_width: f32,
        in_action_card: bool,
    ) -> Self {
        let mut items = Vec::with_capacity(children.len());
        let gap = rem(1.0);
        let mut total_h = 0.0_f32;

        for (idx, child) in children.iter().enumerate() {
            let line_w = rem(0.625);
            let col_gap = rem(0.625);
            let has_card_face = child.card_face().is_some() || child.card_face_url().is_some();
            let card_w = rem(9.375);

            let mut used_left = line_w + col_gap;
            if has_card_face {
                used_left += card_w + col_gap;
            }
            let box_w = (max_width - used_left).max(100.0);

            let pad_top = rem(1.7);
            let pad_right = rem(2.5);
            let pad_bottom = rem(1.15);
            let pad_left = rem(1.8);
            let inner_w = (box_w - pad_left - pad_right).max(50.0);

            let preparing = env.ctx.prepare_skill_to_entity_map.get(&child.id()).cloned();
            let show_cost = has_display_cost(child.entity_type(), child.play_cost());
            let cost_to_draw = if show_cost {
                let raw_cost = child.play_cost().unwrap_or(&[]);
                let costs = if raw_cost.is_empty() {
                    vec![PlayCost {
                        cost_type: "GCG_COST_DICE_SAME".to_string(),
                        count: 0,
                    }]
                } else {
                    raw_cost.to_vec()
                };
                let readonly = is_cost_readonly_entity(child.id()) || preparing.is_some();
                Some((costs, readonly))
            } else {
                None
            };
            let cost_margin_right = if let Some((ref c, _)) = cost_to_draw {
                c.len().min(1) as f32 * rem(5.0)
            } else {
                0.0
            };

            // Determine KeywordIcon
            let (has_icon, icon_is_mask, icon_src) = if has_card_face
                || child.entity_type() == "GCG_RULE_EXPLANATION"
            {
                (false, false, None)
            } else if let Some(ref prep) = preparing {
                (
                    true,
                    false,
                    Some(icon_source(
                        prep.buff_icon.as_deref(),
                        None,
                        prep.buff_icon_url.as_deref(),
                        None,
                        Some(&prep.entity_type),
                        &prep.name,
                    )),
                )
            } else if child.entity_type() == "GCG_SKILL_TAG_VEHICLE" {
                let veh = env.ctx.generic_entities.iter().find(|ent| {
                    ent.skills.iter().any(|sk| sk.id == child.id())
                });
                if let Some(v) = veh {
                    (
                        true,
                        false,
                        Some(icon_source(
                            v.buff_icon.as_deref(),
                            None,
                            v.buff_icon_url.as_deref(),
                            None,
                            Some(&v.entity_type),
                            &v.name,
                        )),
                    )
                } else {
                    (
                        true,
                        false,
                        Some(icon_source_for_child(child)),
                    )
                }
            } else {
                let is_mask = matches!(
                    child.entity_type(),
                    "GCG_SKILL_TAG_A"
                        | "GCG_SKILL_TAG_E"
                        | "GCG_SKILL_TAG_Q"
                        | "GCG_SKILL_TAG_PASSIVE"
                );
                (true, is_mask, Some(icon_source_for_child(child)))
            };

            let icon_footprint = if has_icon {
                rem(5.2) + rem(0.6) - rem(0.2) // 5.6rem
            } else {
                0.0
            };
            let title_box_w = (inner_w - icon_footprint - cost_margin_right).max(40.0);

            let title_layout = env.layout_text_simple(
                child.name(),
                rem(2.5),
                1.0,
                hex_color("#716a64"),
                Some(title_box_w),
                false,
                true,
            );

            // Tags + IDs
            let mut tb_list: Vec<TagOrBadge> = Vec::new();
            let main_tag = if child.entity_type().is_empty() {
                "GCG_RULE_EXPLANATION"
            } else {
                child.entity_type()
            };
            if let Some(t) = MeasuredKeywordTag::measure(env, main_tag) {
                tb_list.push(TagOrBadge::Tag(t));
            }
            for tag in child.tags() {
                if let Some(t) = MeasuredKeywordTag::measure(env, tag) {
                    tb_list.push(TagOrBadge::Tag(t));
                }
            }
            if preparing.is_some()
                && let Some(t) = MeasuredKeywordTag::measure(env, "GCG_TAG_PREPARE_SKILL") {
                    tb_list.push(TagOrBadge::Tag(t));
                }
            if child.hidden()
                && let Some(t) = MeasuredKeywordTag::measure(env, "GCG_DATA_HIDDEN") {
                    tb_list.push(TagOrBadge::Tag(t));
                }
            if child.remain_after_die()
                && let Some(t) = MeasuredKeywordTag::measure(env, "GCG_DATA_REMAIN") {
                    tb_list.push(TagOrBadge::Tag(t));
                }
            if matches!(child.entity_type(), "GCG_CARD_SUMMON" | "GCG_CARD_ASSIST")
                && let Some(si) = child.shown_icon()
                    && let Some(t) = MeasuredKeywordTag::measure(env, si) {
                        tb_list.push(TagOrBadge::Tag(t));
                    }

            let make_id_badge = |env: &mut RenderEnv<'_>, id_num: i64| -> TagOrBadge {
                let label = format!("ID: {id_num}");
                let mut sp = TextSpan::new(label, hex_color("#fefef4"));
                sp.apply_lang_spacing = false;
                let laid = env.text.layout_rich(
                    &[RichItem::Span(sp)],
                    &TextOptions {
                        font_family: "HYWH".to_string(),
                        font_size: rem(2.0),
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
                let bw = laid.width + rem(1.0) * 2.0;
                TagOrBadge::Badge(laid, bw, rem(2.5))
            };
            if env.options.display_id {
                tb_list.push(make_id_badge(env, child.id()));
                if let Some(ref prep) = preparing {
                    tb_list.push(make_id_badge(env, prep.id));
                }
            }

            let dims: Vec<(f32, f32)> = tb_list.iter().map(|tb| tb.dims()).collect();
            let mut positions = vec![(0.0_f32, 0.0_f32); tb_list.len()];
            let tags_max_w = (title_box_w - rem(0.15)).max(40.0);
            let tags_height = layout_wrapped_tags(tags_max_w, rem(1.0), dims, |i, px, py| {
                positions[i] = (px, py);
            });
            let tags_and_badges: Vec<_> = tb_list
                .into_iter()
                .zip(positions)
                .map(|(tb, (px, py))| (tb, px, py))
                .collect();

            let buff_box_h = {
                let text_col_h = title_layout.height
                    + if tags_height > 0.0 {
                        rem(0.3) + tags_height
                    } else {
                        0.0
                    };
                let icon_h = if has_icon { rem(5.2) - rem(0.15) } else { 0.0 };
                text_col_h.max(icon_h)
            };

            let desc_justify = if in_action_card {
                env.is_cjk()
            } else {
                true
            };
            let desc_font_size = rem(2.3);
            let desc_items = env.description_to_rich_items(
                child.parsed_description(),
                desc_font_size,
                hex_color("#716864"),
                DescriptionParent::Keyword,
            );
            let desc_layout = env.layout_rich(
                &desc_items,
                desc_font_size,
                1.36,
                Some(inner_w),
                desc_justify,
                true,
            );

            let code_block = MeasuredCodeBlock::measure(env, child.id(), inner_w);
            let code_h = code_block
                .as_ref()
                .map(|cb| rem(1.0) + cb.height)
                .unwrap_or(0.0);

            let box_h = pad_top
                + buff_box_h
                + rem(0.1875)
                + desc_layout.height
                + code_h
                + pad_bottom;

            let wrapper_h = if has_card_face {
                box_h.max(rem(14.625))
            } else {
                box_h
            };

            if idx > 0 {
                total_h += gap;
            }
            total_h += wrapper_h;

            items.push(MeasuredKeywordBox {
                child: child.clone(),
                has_card_face,
                has_icon,
                icon_is_mask,
                icon_src,
                title_layout,
                tags_and_badges,
                tags_height,
                cost_to_draw,
                desc_layout,
                code_block,
                box_width: box_w,
                total_height: wrapper_h,
            });
        }

        Self {
            items,
            total_height: total_h,
        }
    }

    pub fn paint(&self, env: &mut RenderEnv<'_>, canvas: &mut Canvas, x: f32, y: f32) {
        let mut cur_y = y;
        let gap = rem(1.0);
        let line_w = rem(0.625);
        let col_gap = rem(0.625);

        for item in &self.items {
            let h = item.total_height;
            // 1. Brown vertical bar
            canvas.fill_rect(x, cur_y, line_w, h, hex_color("#b4967e"));

            let mut cur_x = x + line_w + col_gap;

            // 2. Optional keyword-card
            if item.has_card_face {
                let card_w = rem(9.375); // 150px
                let pad_top = rem(1.0);
                let pad_bot = rem(6.25); // 100px

                // Bottom cap
                if let Some(bot_pm) = env.get_local(KEYWORD_CARDBACK_BOTTOM) {
                    canvas.draw_pixmap_rect(
                        &bot_pm,
                        cur_x,
                        cur_y + h - pad_bot,
                        card_w,
                        pad_bot,
                        FitMode::Stretch,
                        0.8,
                        Transform::identity(),
                        None,
                    );
                }
                // Repeat-y background aligned to bottom
                let repeat_h = (h - pad_top - pad_bot).max(0.0);
                if repeat_h > 0.0
                    && let Some(rep_pm) = env.get_local(KEYWORD_CARDBACK_REPEAT) {
                        let tile_h = card_w * (rep_pm.height() as f32 / rep_pm.width().max(1) as f32);
                        let top_limit = cur_y + pad_top;
                        let mut tile_bottom = cur_y + h - pad_bot;
                        while tile_bottom > top_limit {
                            let tile_top = tile_bottom - tile_h;
                            if tile_top >= top_limit {
                                canvas.draw_pixmap_rect(
                                    &rep_pm,
                                    cur_x,
                                    tile_top,
                                    card_w,
                                    tile_h,
                                    FitMode::Stretch,
                                    0.8,
                                    Transform::identity(),
                                    None,
                                );
                            } else {
                                // Clip top portion
                                let mut mask = tiny_skia::Mask::new(
                                    canvas.pixmap.width(),
                                    canvas.pixmap.height(),
                                )
                                .unwrap();
                                if let Some(path) = crate::gfx::canvas::rounded_rect_path(
                                    cur_x,
                                    top_limit,
                                    card_w,
                                    tile_bottom - top_limit,
                                    [0.0; 4],
                                ) {
                                    mask.fill_path(
                                        &path,
                                        tiny_skia::FillRule::Winding,
                                        true,
                                        Transform::identity(),
                                    );
                                    canvas.draw_pixmap_rect(
                                        &rep_pm,
                                        cur_x,
                                        tile_top,
                                        card_w,
                                        tile_h,
                                        FitMode::Stretch,
                                        0.8,
                                        Transform::identity(),
                                        Some(&mask),
                                    );
                                }
                            }
                            tile_bottom -= tile_h;
                        }
                    }

                // Face image (top: 2px, left: 1px, 148x230, border-radius: 1rem)
                canvas.fill_rounded_rect(
                    cur_x + 1.0,
                    cur_y + 2.0,
                    148.0,
                    230.0,
                    rem(1.0),
                    hex_color("#cbc0a6"),
                );
                let cf_src = card_face_source(
                    item.child.card_face(),
                    item.child.card_face_url(),
                    item.child.name(),
                );
                if let Some(cf) = env.get_source(&cf_src) {
                    canvas.draw_pixmap_rounded_clipped(
                        &cf,
                        cur_x + 1.0,
                        cur_y + 2.0,
                        148.0,
                        230.0,
                        rem(1.0),
                        FitMode::Cover,
                        1.0,
                        Transform::identity(),
                    );
                }
                if let Some(fr) = env.get_local(KEYWORD_CARD_FRAME) {
                    canvas.draw_pixmap_rect(
                        &fr,
                        cur_x,
                        cur_y,
                        150.0,
                        234.0,
                        FitMode::Stretch,
                        1.0,
                        Transform::identity(),
                        None,
                    );
                }

                cur_x += card_w + col_gap;
            }

            // 3. keyword-box background
            canvas.fill_rounded_rect_radii(
                cur_x,
                cur_y,
                item.box_width,
                h,
                [0.0, rem(1.8), rem(1.8), 0.0],
                hex_color("#f0eadd"),
                Transform::identity(),
            );

            let pad_top = rem(1.7);
            let pad_left = rem(1.8);
            let inner_x = cur_x + pad_left;
            let inner_y = cur_y + pad_top;

            // 4. KeywordIcon
            let mut text_col_x = inner_x;
            if item.has_icon {
                let icon_size = rem(5.2);
                let ix = inner_x - rem(0.2);
                let iy = inner_y - rem(0.15);
                if let Some(ref src) = item.icon_src
                    && let Some(pm) = env.get_source(src) {
                        if item.icon_is_mask {
                            canvas.draw_alpha_mask_tinted(
                                &pm,
                                ix,
                                iy,
                                icon_size,
                                icon_size,
                                hex_color("#716a64"),
                                FitMode::Cover,
                                Transform::identity(),
                            );
                        } else {
                            canvas.draw_pixmap_rect(
                                &pm,
                                ix,
                                iy,
                                icon_size,
                                icon_size,
                                FitMode::Contain,
                                1.0,
                                Transform::identity(),
                                None,
                            );
                        }
                    }
                text_col_x += icon_size + rem(0.6) - rem(0.2);
            }

            // 5. Title & Tags
            env.text.paint(canvas, &item.title_layout, text_col_x, inner_y);
            let tags_y = inner_y + item.title_layout.height + rem(0.3);
            let tags_x = text_col_x + rem(0.15);
            for (tb, px, py) in &item.tags_and_badges {
                match tb {
                    TagOrBadge::Tag(t) => t.paint(env, canvas, tags_x + px, tags_y + py),
                    TagOrBadge::Badge(laid, bw, bh) => {
                        let bg = crate::gfx::canvas::with_alpha(hex_color("#cab5a1"), 0.5);
                        canvas.fill_rounded_rect(
                            tags_x + px,
                            tags_y + py,
                            *bw,
                            *bh,
                            rem(0.25),
                            bg,
                        );
                        let tx = tags_x + px + rem(1.0);
                        let ty = tags_y + py + (*bh - laid.height) * 0.5 + rem(0.15) * 0.5;
                        env.text.paint(canvas, laid, tx, ty);
                    }
                }
            }

            // 6. Optional Cost
            if let Some((ref costs, readonly)) = item.cost_to_draw {
                paint_cost_group(
                    env,
                    canvas,
                    CostKind::Keyword,
                    costs,
                    readonly,
                    cur_x,
                    cur_y,
                    cur_x + item.box_width,
                    Transform::identity(),
                );
            }

            // 7. Description
            let buff_box_h = {
                let text_col_h = item.title_layout.height
                    + if item.tags_height > 0.0 {
                        rem(0.3) + item.tags_height
                    } else {
                        0.0
                    };
                let icon_h = if item.has_icon {
                    rem(5.2) - rem(0.15)
                } else {
                    0.0
                };
                text_col_h.max(icon_h)
            };
            let desc_y = inner_y + buff_box_h + rem(0.1875);
            env.text.paint(canvas, &item.desc_layout, inner_x, desc_y);

            // 8. CodeBlock
            if let Some(ref cb) = item.code_block {
                cb.paint(
                    env,
                    canvas,
                    inner_x,
                    desc_y + item.desc_layout.height + rem(1.0),
                );
            }

            cur_y += h + gap;
        }
    }
}

fn icon_source_for_child(child: &ParsedChild) -> crate::model::ImageSource {
    match child {
        ParsedChild::Skill(s) => icon_source(
            None,
            s.raw.icon.as_deref(),
            None,
            s.raw.icon_url.as_deref(),
            Some(&s.raw.skill_type),
            &s.raw.name,
        ),
        ParsedChild::Entity(e) => icon_source(
            e.raw.buff_icon.as_deref(),
            None,
            e.raw.buff_icon_url.as_deref(),
            None,
            Some(&e.raw.entity_type),
            &e.raw.name,
        ),
        ParsedChild::Keyword(k) => crate::model::ImageSource::Placeholder {
            w: 128,
            h: 128,
            label: k.raw.name.clone(),
        },
    }
}
