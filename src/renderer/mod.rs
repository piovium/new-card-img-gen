pub mod action_card;
pub mod balance;
pub mod card_face;
pub mod character;
pub mod children;
pub mod code_block;
pub mod cost;
pub mod page_title;
pub mod shared;
pub mod skill_box;
pub mod tag;

use crate::assets::{ImageKey, ImageMap};
use crate::constants::{DEFAULT_LOGO, HEADER_DECOR, HEADER_DECOR_ONECARD};
use crate::gfx::text::{LaidOutText, RichItem, TextAlign, TextOptions, TextSpan};
use crate::gfx::{hex_color, rem, Canvas, FitMode, FontRegistry};
use crate::model::{
    AllRawData, CodeAnalyzerResult, ParsedActionCard, ParsedCharacter, RenderFormat, RenderMode,
    RenderOptions,
};
use crate::parser::{
    collect_dependency_code_entries, collect_visible_code_ids, create_render_context,
    get_versioned_action_cards, parse_action_card, parse_character,
};
use action_card::MeasuredActionCard;
use balance::MeasuredBalanceAdjustment;
use character::MeasuredCharacter;
use code_block::MeasuredCodeBlock;
use image::{codecs::jpeg::JpegEncoder, codecs::png::PngEncoder, ImageEncoder};
use page_title::{paint_watermark, MeasuredPageTitle};
use shared::RenderEnv;
use std::io::Cursor;
use tiny_skia::{Pixmap, Transform};

pub const CANVAS_WIDTH: f32 = 1712.0;

pub struct PreparedRenderData {
    pub character: Option<ParsedCharacter>,
    pub action_cards: Vec<ParsedActionCard>,
}

pub fn prepare_render_data(data: &AllRawData, options: &RenderOptions) -> PreparedRenderData {
    let mut ctx = create_render_context(data, options.language);
    let mut character = None;
    let mut action_cards = Vec::new();

    match options.mode {
        RenderMode::Character => {
            if let Some(ch) = data.characters.iter().find(|c| c.id == options.character_id) {
                character = Some(parse_character(&mut ctx, ch));
                for ent in data
                    .entities
                    .iter()
                    .filter(|ac| ac.related_character_id == Some(ch.id))
                {
                    action_cards.push(parse_action_card(&mut ctx, ent));
                }
            }
        }
        RenderMode::SingleActionCard => {
            if let Some(ac) = data.entities.iter().find(|c| c.id == options.action_card_id) {
                action_cards.push(parse_action_card(&mut ctx, ac));
            }
        }
        RenderMode::VersionedActionCards => {
            if options.version.starts_with('v') {
                let collected = get_versioned_action_cards(
                    &data.entities,
                    &options.version,
                    options.include_talent,
                );
                for (idx, ac) in collected.into_iter().enumerate() {
                    let selected = options
                        .versioned_action_card_selection
                        .as_ref()
                        .and_then(|sel| sel.get(idx).copied())
                        .unwrap_or(true);
                    if selected {
                        action_cards.push(parse_action_card(&mut ctx, ac));
                    }
                }
            }
        }
        RenderMode::BalanceAdjustment => {}
    }

    PreparedRenderData {
        character,
        action_cards,
    }
}

pub fn render_to_pixmap(
    data: &AllRawData,
    options: &RenderOptions,
    prepared: &PreparedRenderData,
    images: &ImageMap,
    code_results: Option<&[CodeAnalyzerResult]>,
    fonts: &FontRegistry,
) -> Pixmap {
    let ctx = create_render_context(data, options.language);
    let mut env = RenderEnv::new(options, data, &ctx, images, code_results, fonts);

    let is_single_action_card = options.mode == RenderMode::SingleActionCard;
    let is_empty = prepared.character.is_none()
        && prepared.action_cards.is_empty()
        && options.mode != RenderMode::BalanceAdjustment;

    let pad_top = if is_empty {
        rem(2.5)
    } else if is_single_action_card {
        0.0
    } else {
        rem(9.0)
    };
    let pad_x = rem(4.0);
    let pad_bottom = rem(2.5);
    let inner_w = CANVAS_WIDTH - pad_x * 2.0; // 1584px
    let gap = rem(2.0);

    // 1. Measure components in DOM order, tracking sibling index for CSS :nth-child parity
    let mut dom_child_idx = 0usize;
    if options
        .watermark_text
        .as_deref()
        .is_some_and(|t| !t.trim().is_empty())
    {
        // <Watermark> renders <svg> + <hr> when non-empty
        dom_child_idx += 2;
    }

    let page_title = env
        .format_page_title()
        .map(|txt| MeasuredPageTitle::measure(&mut env, &txt));
    if page_title.is_some() {
        dom_child_idx += 1;
    }

    let balance_adj = if options.mode == RenderMode::BalanceAdjustment {
        dom_child_idx += 1;
        Some(MeasuredBalanceAdjustment::measure(
            &mut env,
            &options.adjustments,
            inner_w,
        ))
    } else {
        None
    };

    let character_comp = prepared.character.as_ref().map(|ch| {
        dom_child_idx += 1;
        MeasuredCharacter::measure(&mut env, ch, inner_w)
    });

    // Track whether an ActionCard is :first-of-type (i.e. first <div> inside .layout:
    // true only when there is no PageTitle, no BalanceAdjustment, no Character before it)
    let first_action_card_is_first_div =
        page_title.is_none() && balance_adj.is_none() && character_comp.is_none();

    let mut action_card_comps = Vec::with_capacity(prepared.action_cards.len());
    for (idx, ac) in prepared.action_cards.iter().enumerate() {
        dom_child_idx += 1; // 1-based CSS nth-child
        let is_even = dom_child_idx.is_multiple_of(2);
        // Normal: even -> row (image on right), odd -> row-reverse (image on left)
        // Mirrored (.flip): inverted
        let image_on_left = if options.mirrored_layout {
            is_even
        } else {
            !is_even
        };
        let extra_margin_top = if idx == 0 && first_action_card_is_first_div {
            rem(10.0)
        } else {
            0.0
        };
        let measured = MeasuredActionCard::measure(&mut env, ac, image_on_left);
        action_card_comps.push((measured, extra_margin_top));
    }

    let empty_layout = if is_empty {
        Some(env.layout_text_simple(
            "无数据",
            rem(2.5),
            1.2,
            hex_color("#716864"),
            Some(inner_w),
            false,
            false,
        ))
    } else {
        None
    };

    // Dependency code section
    let mut dep_title: Option<LaidOutText> = None;
    let mut dep_blocks: Vec<MeasuredCodeBlock> = Vec::new();
    if options.debug {
        let visible_ids =
            collect_visible_code_ids(prepared.character.as_ref(), &prepared.action_cards);
        let deps = collect_dependency_code_entries(&visible_ids, code_results);
        if !deps.is_empty() {
            dep_title = Some(env.layout_text_simple(
                "Dependencies",
                rem(2.5),
                1.0,
                hex_color("#716864"),
                Some(inner_w - rem(3.0)),
                false,
                true,
            ));
            for entry in deps {
                if let Some(cb) =
                    MeasuredCodeBlock::measure(&mut env, entry.id, inner_w - rem(3.0))
                {
                    dep_blocks.push(cb);
                }
            }
        }
    }

    // Footer .version-layout
    let version_display = options
        .author_name
        .clone()
        .or_else(|| env.format_version_text())
        .unwrap_or_default();
    let mut ver_span = TextSpan::new(version_display, hex_color("#bdb6af"));
    ver_span.apply_lang_spacing = false;
    let ver_text_layout = env.text.layout_rich(
        &[RichItem::Span(ver_span)],
        &TextOptions {
            font_family: "HYWH".to_string(),
            font_size: rem(2.25),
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
    let ver_pill_w = ver_text_layout.width + rem(1.5) + rem(2.0);
    let ver_pill_h = rem(3.2);

    let logo_pm = options
        .author_image_url
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|u| images.get(&ImageKey::RemoteUrl(u.to_string())).cloned())
        .or_else(|| env.get_local(DEFAULT_LOGO));
    let logo_h = rem(8.0);
    let logo_w = logo_pm
        .as_ref()
        .map(|pm| logo_h * (pm.width() as f32 / pm.height().max(1) as f32))
        .unwrap_or(0.0);
    // .version-layout has margin: -1.5rem 1.5rem; logo has margin-top: -0.5rem
    let footer_h = if logo_pm.is_some() {
        logo_h - rem(0.5)
    } else {
        ver_pill_h
    };

    // 2. Compute total canvas height
    let mut blocks_h = 0.0_f32;
    let mut block_count = 0usize;
    let mut add_block = |h: f32| {
        if block_count > 0 {
            blocks_h += gap;
        }
        blocks_h += h;
        block_count += 1;
    };

    if let Some(ref pt) = page_title {
        add_block(pt.height);
    }
    if let Some(ref ba) = balance_adj {
        add_block(ba.total_height);
    }
    if let Some(ref ch) = character_comp {
        add_block(ch.total_height);
    }
    for (ac, extra_mt) in &action_card_comps {
        add_block(extra_mt + ac.total_height);
    }
    if let Some(ref emp) = empty_layout {
        add_block(emp.height);
    }
    if let Some(ref dt) = dep_title {
        let mut sec_h = dt.height;
        for cb in &dep_blocks {
            sec_h += rem(0.75) + cb.height;
        }
        add_block(sec_h);
    }

    // Footer margin-top & margin-bottom: -1.5rem
    if block_count > 0 {
        blocks_h += gap;
    }
    let footer_net_h = (footer_h - rem(3.0)).max(rem(2.0));
    let total_height = (pad_top + blocks_h + footer_net_h + pad_bottom).ceil() as u32;

    // 3. Paint!
    let mut canvas = Canvas::new(CANVAS_WIDTH as u32, total_height.max(1));
    canvas.fill(hex_color("#f7f7eb"));

    if !is_empty {
        let decor_rel = if is_single_action_card {
            HEADER_DECOR_ONECARD
        } else {
            HEADER_DECOR
        };
        if let Some(decor) = env.get_local(decor_rel) {
            let dh = CANVAS_WIDTH * (decor.height() as f32 / decor.width().max(1) as f32);
            canvas.draw_pixmap_rect(
                &decor,
                0.0,
                0.0,
                CANVAS_WIDTH,
                dh,
                FitMode::Stretch,
                1.0,
                Transform::identity(),
                None,
            );
        }
    }

    let mut cur_y = pad_top;
    if let Some(ref pt) = page_title {
        pt.paint(&mut env, &mut canvas, pad_x, cur_y);
        cur_y += pt.height + gap;
    }
    if let Some(ref ba) = balance_adj {
        ba.paint(&mut env, &mut canvas, pad_x, cur_y);
        cur_y += ba.total_height + gap;
    }
    if let Some(ref ch) = character_comp {
        ch.paint(&mut env, &mut canvas, pad_x, cur_y);
        cur_y += ch.total_height + gap;
    }
    for (ac, extra_mt) in &action_card_comps {
        cur_y += extra_mt;
        ac.paint(&mut env, &mut canvas, pad_x, cur_y);
        cur_y += ac.total_height + gap;
    }
    if let Some(ref emp) = empty_layout {
        env.text.paint(&mut canvas, emp, pad_x, cur_y);
        cur_y += emp.height + gap;
    }
    if let Some(ref dt) = dep_title {
        let sx = pad_x + rem(1.5);
        env.text.paint(&mut canvas, dt, sx, cur_y);
        let mut dy = cur_y + dt.height;
        for cb in &dep_blocks {
            dy += rem(0.75);
            cb.paint(&mut env, &mut canvas, sx, dy);
            dy += cb.height;
        }
        cur_y = dy + gap;
    }

    // Footer .version-layout (margin: -1.5rem 1.5rem)
    let footer_y = cur_y + rem(-1.5);
    let footer_x = pad_x + rem(1.5);
    let footer_w = inner_w - rem(3.0);
    let pill_y = footer_y + (footer_h - ver_pill_h) * 0.5;
    canvas.fill_rounded_rect(
        footer_x,
        pill_y,
        ver_pill_w,
        ver_pill_h,
        rem(1.6),
        hex_color("#fefef4"),
    );
    canvas.stroke_rounded_rect(
        footer_x,
        pill_y,
        ver_pill_w,
        ver_pill_h,
        rem(1.6),
        1.0,
        hex_color("#b4967e"),
    );
    env.text.paint(
        &mut canvas,
        &ver_text_layout,
        footer_x + rem(1.5),
        pill_y + (ver_pill_h - ver_text_layout.height) * 0.5 + rem(0.3) * 0.5,
    );

    if let Some(ref lpm) = logo_pm {
        let lx = footer_x + footer_w - logo_w;
        let ly = footer_y + rem(-0.5);
        canvas.draw_pixmap_rect(
            lpm,
            lx,
            ly,
            logo_w,
            logo_h,
            FitMode::Contain,
            0.8,
            Transform::identity(),
            None,
        );
    }

    // Watermark overlay on top
    if let Some(ref wm) = options.watermark_text {
        paint_watermark(&mut env, &mut canvas, wm);
    }

    canvas.pixmap
}

pub fn encode_pixmap(
    pixmap: &Pixmap,
    format: RenderFormat,
    quality: f32,
) -> Result<Vec<u8>, String> {
    let rgba = crate::gfx::canvas::pixmap_to_rgba(pixmap);
    let (w, h) = rgba.dimensions();
    let mut out = Vec::new();
    match format {
        RenderFormat::Png => {
            let encoder = PngEncoder::new_with_quality(
                &mut out,
                image::codecs::png::CompressionType::Fast,
                image::codecs::png::FilterType::Sub,
            );
            encoder
                .write_image(rgba.as_raw(), w, h, image::ExtendedColorType::Rgba8)
                .map_err(|e| e.to_string())?;
        }
        RenderFormat::Jpeg => {
            let rgb = image::DynamicImage::ImageRgba8(rgba).to_rgb8();
            let q = (quality.clamp(0.01, 1.0) * 100.0).round() as u8;
            let mut encoder = JpegEncoder::new_with_quality(&mut out, q);
            encoder
                .encode(rgb.as_raw(), w, h, image::ExtendedColorType::Rgb8)
                .map_err(|e| e.to_string())?;
        }
        RenderFormat::Webp => {
            let dyn_img = image::DynamicImage::ImageRgba8(rgba);
            let mut cursor = Cursor::new(&mut out);
            dyn_img
                .write_to(&mut cursor, image::ImageFormat::WebP)
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(out)
}
