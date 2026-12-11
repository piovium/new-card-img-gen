use crate::constants::{
    adjustment_subject_label, adjustment_type_label, card_face_source, description_icon_image,
    tag_image_path, DescriptionIconDef, NEW_SIGN_CHS, NEW_SIGN_EN, OLD_SIGN_CHS, OLD_SIGN_EN,
};
use crate::gfx::blur::blur_pixmap_inplace;
use crate::gfx::canvas::{apply_gradient_masks, resize_pixmap_hq};
use crate::gfx::text::{LaidOutText, RichItem, TextSpan};
use crate::gfx::{hex_color, rem, Canvas, FitMode};
use crate::model::{AdjustmentData, AdjustmentRecord, Language};
use crate::renderer::shared::RenderEnv;
use regex::Regex;
use std::sync::LazyLock;
use tiny_skia::Transform;

static RE_ADJ: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(<b>.*?</b>|\{SPRITE_PRESET#(\d+)\})").unwrap());

enum RecordBody {
    Inline {
        old_layout: LaidOutText,
        arrow_layout: LaidOutText,
        new_layout: LaidOutText,
    },
    Blocks {
        old_layout: Option<LaidOutText>,
        new_layout: Option<LaidOutText>,
        show_old_sign: bool,
        show_new_sign: bool,
    },
}

struct MeasuredRecord {
    title_layout: LaidOutText,
    body: RecordBody,
    height: f32,
}

struct MeasuredAdjustmentCard {
    name_layout: LaidOutText,
    card_face_src: Option<crate::model::ImageSource>,
    offset: f32,
    records: Vec<MeasuredRecord>,
    width: f32,
    height: f32,
}

pub struct MeasuredBalanceAdjustment {
    cards: Vec<MeasuredAdjustmentCard>,
    pub total_height: f32,
}

impl MeasuredBalanceAdjustment {
    pub fn measure(
        env: &mut RenderEnv<'_>,
        adjustments: &[AdjustmentData],
        max_width: f32,
    ) -> Self {
        let mut cards = Vec::with_capacity(adjustments.len());
        let gap = rem(2.0);
        let mut total_h = 0.0_f32;

        // Build lookup map of id -> name
        let mut name_map = std::collections::HashMap::new();
        for c in &env.data.characters {
            name_map.insert(c.id, c.name.as_str());
            for sk in &c.skills {
                name_map.insert(sk.id, sk.name.as_str());
            }
        }
        for e in &env.data.entities {
            name_map.insert(e.id, e.name.as_str());
            for sk in &e.skills {
                name_map.insert(sk.id, sk.name.as_str());
            }
        }

        for (idx, adj) in adjustments.iter().enumerate() {
            let card_w = max_width - rem(3.0);
            let pad_top = rem(2.0);
            let pad_x = rem(1.75);
            let pad_bottom = rem(1.125);
            let inner_w = card_w - pad_x * 2.0;

            let (name, card_face_src) = if let Some(pid) = adj.id.as_i64() {
                if let Some(ch) = env.data.characters.iter().find(|c| c.id == pid) {
                    (
                        ch.name.clone(),
                        Some(card_face_source(
                            Some(&ch.card_face),
                            ch.card_face_url.as_deref(),
                            &ch.name,
                        )),
                    )
                } else if let Some(ent) = env.data.entities.iter().find(|e| e.id == pid) {
                    let cf = ent.card_face.as_deref().filter(|s| !s.is_empty()).map(|s| {
                        card_face_source(Some(s), ent.card_face_url.as_deref(), &ent.name)
                    });
                    (ent.name.clone(), cf)
                } else {
                    (adj.id.as_string(), None)
                }
            } else {
                (adj.id.as_string(), None)
            };

            let wide = card_face_src.is_none();
            let title_max_w = inner_w * 0.85;
            let name_layout =
                env.layout_text_simple(&name, 79.0, 1.0, hex_color("#716864"), Some(title_max_w), false, true);

            let records_w = if wide { inner_w } else { rem(72.0) };
            let mut records = Vec::with_capacity(adj.adjustment.len());
            let mut records_h = 0.0_f32;
            let rec_gap = rem(0.125);

            for (ri, rec) in adj.adjustment.iter().enumerate() {
                let mr = measure_record(env, rec, &name_map, records_w);
                if ri > 0 {
                    records_h += rec_gap;
                }
                records_h += mr.height;
                records.push(mr);
            }

            let card_h = (pad_top
                + name_layout.height
                + rem(1.0)
                + 2.0
                + rem(0.25)
                + records_h
                + pad_bottom)
                .max(rem(12.0));

            if idx > 0 {
                total_h += gap;
            }
            total_h += card_h;

            cards.push(MeasuredAdjustmentCard {
                name_layout,
                card_face_src,
                offset: adj.offset,
                records,
                width: card_w,
                height: card_h,
            });
        }

        Self {
            cards,
            total_height: total_h,
        }
    }

    pub fn paint(&self, env: &mut RenderEnv<'_>, canvas: &mut Canvas, container_x: f32, y: f32) {
        let mut cur_y = y;
        let gap = rem(2.0);
        let old_sign_rel = match env.options.language {
            Language::CHS => OLD_SIGN_CHS,
            Language::EN => OLD_SIGN_EN,
        };
        let new_sign_rel = match env.options.language {
            Language::CHS => NEW_SIGN_CHS,
            Language::EN => NEW_SIGN_EN,
        };
        let sign_h = rem(2.5) * 1.4; // 1.4em

        for card in &self.cards {
            let cx = container_x + rem(1.5);
            let radius = rem(1.8);
            canvas.fill_rounded_rect(
                cx,
                cur_y,
                card.width,
                card.height,
                radius,
                hex_color("#fefef4"),
            );

            // Right-side blurred & faded card face
            if let Some(ref cf_src) = card.card_face_src
                && let Some(cf) = env.get_source(cf_src) {
                    let face_box_w = rem(28.0);
                    let face_box_h = card.height;
                    let mut buf = Canvas::new(face_box_w.ceil() as u32, face_box_h.ceil() as u32);

                    // Blurred background (height: 110%, aspect 7/12, blur(32px), opacity 0.9)
                    let bg_h = face_box_h * 1.10;
                    let bg_w = bg_h * 7.0 / 12.0;
                    let bg_scaled = resize_pixmap_hq(&cf, bg_w.round().max(1.0) as u32, bg_h.round().max(1.0) as u32);
                    let mut bg_buf = Canvas::new(face_box_w.ceil() as u32, face_box_h.ceil() as u32);
                    bg_buf.draw_pixmap_rect(
                        &bg_scaled,
                        (face_box_w - bg_w) * 0.5,
                        (face_box_h - bg_h) * 0.5,
                        bg_w,
                        bg_h,
                        FitMode::Stretch,
                        0.9,
                        Transform::identity(),
                        None,
                    );
                    blur_pixmap_inplace(&mut bg_buf.pixmap, 16.0);
                    buf.pixmap.draw_pixmap(
                        0,
                        0,
                        bg_buf.pixmap.as_ref(),
                        &tiny_skia::PixmapPaint::default(),
                        Transform::identity(),
                        None,
                    );

                    // Foreground card face with vertical gradient mask + offset
                    let fg_w = face_box_w;
                    let fg_h = fg_w * (cf.height() as f32 / cf.width().max(1) as f32);
                    let fg_scaled = resize_pixmap_hq(&cf, fg_w.round().max(1.0) as u32, fg_h.round().max(1.0) as u32);
                    let fg_masked = apply_gradient_masks(
                        &fg_scaled,
                        &[(0.0, 0.0), (0.15, 1.0), (0.85, 1.0), (1.0, 0.0)],
                        &[],
                    );
                    let fg_y = (face_box_h - fg_h) * 0.5 + rem(card.offset - 0.25);
                    buf.draw_pixmap_rect(
                        &fg_masked,
                        0.0,
                        fg_y,
                        fg_w,
                        fg_h,
                        FitMode::Stretch,
                        1.0,
                        Transform::identity(),
                        None,
                    );

                    // Horizontal gradient mask: transparent 0% -> black 75%
                    let combined_masked = apply_gradient_masks(
                        &buf.pixmap,
                        &[],
                        &[(0.0, 0.0), (0.75, 1.0), (1.0, 1.0)],
                    );
                    // Clip inside card rounded rect
                    if let Some(clip_path) =
                        crate::gfx::canvas::rounded_rect_path(cx, cur_y, card.width, card.height, [radius; 4])
                    {
                        let mut mask =
                            tiny_skia::Mask::new(canvas.pixmap.width(), canvas.pixmap.height()).unwrap();
                        mask.fill_path(&clip_path, tiny_skia::FillRule::Winding, true, Transform::identity());
                        canvas.draw_pixmap_rect(
                            &combined_masked,
                            cx + card.width - face_box_w,
                            cur_y,
                            face_box_w,
                            face_box_h,
                            FitMode::Stretch,
                            1.0,
                            Transform::identity(),
                            Some(&mask),
                        );
                    }
                }

            canvas.stroke_rounded_rect(
                cx,
                cur_y,
                card.width,
                card.height,
                radius,
                1.0,
                hex_color("#b4967e"),
            );

            let pad_top = rem(2.0);
            let pad_x = rem(1.75);
            let inner_x = cx + pad_x;
            let inner_w = card.width - pad_x * 2.0;

            env.text
                .paint(canvas, &card.name_layout, inner_x, cur_y + pad_top);

            let dashed_y = cur_y + pad_top + card.name_layout.height + rem(1.0);
            let dashed_w = if card.card_face_src.is_none() {
                inner_w
            } else {
                inner_w * 0.75
            };
            canvas.draw_dashed_line(inner_x, dashed_y, dashed_w, 2.0, hex_color("#e6e1d4"));

            let mut ry = dashed_y + 2.0 + rem(0.25);
            for (ri, rec) in card.records.iter().enumerate() {
                if ri > 0 {
                    ry += rem(0.125);
                }
                let rec_pad = rem(0.5);
                let rx = inner_x + rec_pad;
                let mut r_cur_y = ry + rec_pad;
                env.text.paint(canvas, &rec.title_layout, rx, r_cur_y);
                r_cur_y += rec.title_layout.height;

                match &rec.body {
                    RecordBody::Inline {
                        old_layout,
                        arrow_layout,
                        new_layout,
                        ..
                    } => {
                        let mut ix = rx;
                        let line_h = old_layout.height.max(new_layout.height).max(sign_h);
                        if let Some(old_pm) = env.get_local(old_sign_rel) {
                            let sw = sign_h * (old_pm.width() as f32 / old_pm.height().max(1) as f32);
                            canvas.draw_pixmap_rect(
                                &old_pm,
                                ix,
                                r_cur_y + (line_h - sign_h) * 0.5 + rem(-0.15),
                                sw,
                                sign_h,
                                FitMode::Contain,
                                1.0,
                                Transform::identity(),
                                None,
                            );
                            ix += sw + rem(0.5);
                        }
                        env.text.paint(
                            canvas,
                            old_layout,
                            ix,
                            r_cur_y + (line_h - old_layout.height) * 0.5,
                        );
                        ix += old_layout.width + rem(0.5);

                        env.text.paint(
                            canvas,
                            arrow_layout,
                            ix + rem(0.25),
                            r_cur_y + (line_h - arrow_layout.height) * 0.5,
                        );
                        ix += arrow_layout.width + rem(0.5) + rem(0.5);

                        if let Some(new_pm) = env.get_local(new_sign_rel) {
                            let sw = sign_h * (new_pm.width() as f32 / new_pm.height().max(1) as f32);
                            canvas.draw_pixmap_rect(
                                &new_pm,
                                ix,
                                r_cur_y + (line_h - sign_h) * 0.5 + rem(-0.15),
                                sw,
                                sign_h,
                                FitMode::Contain,
                                1.0,
                                Transform::identity(),
                                None,
                            );
                            ix += sw + rem(0.5);
                        }
                        env.text.paint(
                            canvas,
                            new_layout,
                            ix,
                            r_cur_y + (line_h - new_layout.height) * 0.5,
                        );
                    }
                    RecordBody::Blocks {
                        old_layout,
                        new_layout,
                        show_old_sign,
                        show_new_sign,
                    } => {
                        if let Some(ol) = old_layout {
                            let mut bx = rx;
                            if *show_old_sign
                                && let Some(old_pm) = env.get_local(old_sign_rel) {
                                    let sw = sign_h
                                        * (old_pm.width() as f32 / old_pm.height().max(1) as f32);
                                    canvas.draw_pixmap_rect(
                                        &old_pm,
                                        bx,
                                        r_cur_y,
                                        sw,
                                        sign_h,
                                        FitMode::Contain,
                                        1.0,
                                        Transform::identity(),
                                        None,
                                    );
                                    bx += sw + rem(0.25);
                                }
                            env.text.paint(canvas, ol, bx, r_cur_y);
                            r_cur_y += ol.height.max(if *show_old_sign { sign_h } else { 0.0 });
                        }
                        if let Some(nl) = new_layout {
                            let mut bx = rx;
                            if *show_new_sign
                                && let Some(new_pm) = env.get_local(new_sign_rel) {
                                    let sw = sign_h
                                        * (new_pm.width() as f32 / new_pm.height().max(1) as f32);
                                    canvas.draw_pixmap_rect(
                                        &new_pm,
                                        bx,
                                        r_cur_y,
                                        sw,
                                        sign_h,
                                        FitMode::Contain,
                                        1.0,
                                        Transform::identity(),
                                        None,
                                    );
                                    bx += sw + rem(0.25);
                                }
                            env.text.paint(canvas, nl, bx, r_cur_y);
                        }
                    }
                }

                ry += rec.height;
            }

            cur_y += card.height + gap;
        }
    }
}

fn parse_adjustment_rich(env: &RenderEnv<'_>, text: &str, font_size: f32) -> Vec<RichItem> {
    if text.is_empty() {
        return Vec::new();
    }
    let mut items = Vec::new();
    let mut cur = 0;
    for cap in RE_ADJ.captures_iter(text) {
        let m = cap.get(0).unwrap();
        if m.start() > cur {
            items.push(RichItem::Span(TextSpan::new(
                &text[cur..m.start()],
                hex_color("#9d918c"),
            )));
        }
        let whole = m.as_str();
        if whole.starts_with("<b>") {
            let inner = whole
                .strip_prefix("<b>")
                .and_then(|s| s.strip_suffix("</b>"))
                .unwrap_or(whole);
            items.push(RichItem::Span(TextSpan::new(inner, hex_color("#716864"))));
        } else if let Some(id_m) = cap.get(2)
            && let Ok(id) = id_m.as_str().parse::<i64>()
                && let Some(def) = description_icon_image(id) {
                    match def {
                        DescriptionIconDef::Image(rel) => {
                            if let Some(pm) = env.get_local(rel) {
                                let w = 1.2 * font_size;
                                let h = w * (pm.height() as f32 / pm.width().max(1) as f32);
                                items.push(RichItem::Icon(crate::gfx::InlineIconSpec {
                                    pixmap: pm,
                                    width: w,
                                    height: h,
                                    vertical_align_px: -0.20 * font_size,
                                    pad_left: rem(0.25),
                                    pad_right: rem(0.25),
                                    nobreak_after: false,
                                }));
                            }
                        }
                        DescriptionIconDef::TagIcon(tag) => {
                            if let Some(rel) = tag_image_path(tag)
                                && let Some(pm) = env.get_local(&rel) {
                                    items.push(RichItem::MaskIcon(crate::gfx::InlineMaskIconSpec {
                                        mask: pm,
                                        color: hex_color("#716864"),
                                        size: 1.2 * font_size,
                                        vertical_align_px: -0.18 * font_size,
                                        pad_left: rem(0.1),
                                        pad_right: rem(0.1),
                                        nobreak_after: false,
                                    }));
                                }
                        }
                    }
                }
        cur = m.end();
    }
    if cur < text.len() {
        items.push(RichItem::Span(TextSpan::new(
            &text[cur..],
            hex_color("#9d918c"),
        )));
    }
    items
}

fn measure_record(
    env: &mut RenderEnv<'_>,
    rec: &AdjustmentRecord,
    names: &std::collections::HashMap<i64, &str>,
    records_w: f32,
) -> MeasuredRecord {
    let lang = env.options.language;
    let parsed_id = rec.id.as_i64();
    let title = if parsed_id.is_none() {
        rec.id.as_string()
    } else {
        let type_label = adjustment_type_label(lang, &rec.adj_type);
        let adj_text = match lang {
            Language::CHS => "调整：",
            Language::EN => " adjustment:",
        };
        if rec.subject == "self" {
            format!("{type_label}{adj_text}")
        } else {
            let subj_label = adjustment_subject_label(lang, &rec.subject);
            let name = parsed_id
                .and_then(|id| names.get(&id).copied())
                .unwrap_or("");
            let rec_name = match lang {
                Language::CHS => format!("「{name}」"),
                Language::EN => format!(" \"{name}\" "),
            };
            format!("{subj_label}{rec_name}{type_label}{adj_text}")
        }
    };

    let font_size = rem(2.5);
    let inner_w = records_w - rem(1.0); // padding: 0.5rem
    let title_layout = env.layout_text_simple(
        &title,
        font_size,
        1.5,
        hex_color("#aa8d76"),
        Some(inner_w),
        false,
        true,
    );

    let is_inline = rec.adj_type == "hp" || rec.adj_type == "cost";
    let has_old = !rec.old_data.is_empty();
    let has_new = !rec.new_data.is_empty();
    let sign_w = font_size * 1.4;

    let body = if is_inline {
        let old_items = parse_adjustment_rich(env, &rec.old_data, font_size);
        let new_items = parse_adjustment_rich(env, &rec.new_data, font_size);
        let old_layout = env.layout_rich(&old_items, font_size, 1.5, None, false, false);
        let new_layout = env.layout_rich(&new_items, font_size, 1.5, None, false, false);
        let arrow_layout = env.layout_text_simple(
            "→",
            font_size,
            1.5,
            hex_color("#9d918c"),
            None,
            false,
            false,
        );
        RecordBody::Inline {
            old_layout,
            arrow_layout,
            new_layout,
        }
    } else {
        let old_layout = if has_old {
            let bw = if has_new {
                inner_w - sign_w - rem(0.25)
            } else {
                inner_w
            };
            let items = parse_adjustment_rich(env, &rec.old_data, font_size);
            Some(env.layout_rich(&items, font_size, 1.5, Some(bw), env.is_cjk(), true))
        } else {
            None
        };
        let new_layout = if has_new {
            let bw = if has_old {
                inner_w - sign_w - rem(0.25)
            } else {
                inner_w
            };
            let items = parse_adjustment_rich(env, &rec.new_data, font_size);
            Some(env.layout_rich(&items, font_size, 1.5, Some(bw), env.is_cjk(), true))
        } else {
            None
        };
        RecordBody::Blocks {
            old_layout,
            new_layout,
            show_old_sign: has_new,
            show_new_sign: has_old,
        }
    };

    let body_h = match &body {
        RecordBody::Inline {
            old_layout,
            new_layout,
            ..
        } => old_layout.height.max(new_layout.height).max(sign_w),
        RecordBody::Blocks {
            old_layout,
            new_layout,
            show_old_sign,
            show_new_sign,
        } => {
            let oh = old_layout
                .as_ref()
                .map(|l| l.height.max(if *show_old_sign { sign_w } else { 0.0 }))
                .unwrap_or(0.0);
            let nh = new_layout
                .as_ref()
                .map(|l| l.height.max(if *show_new_sign { sign_w } else { 0.0 }))
                .unwrap_or(0.0);
            oh + nh
        }
    };

    let total_rec_h = rem(1.0) + title_layout.height + body_h;
    MeasuredRecord {
        title_layout,
        body,
        height: total_rec_h,
    }
}
