use crate::gfx::canvas::{rounded_rect_path, Canvas, FitMode};
use parley::fontique::{Blob, FontInfoOverride};
use parley::{
    Alignment, AlignmentOptions, BreakReason, FontContext, FontFamily, FontFamilyName,
    GenericFamily, InlineBox, Layout, LayoutContext, LineHeight, OverflowWrap, PositionedLayoutItem,
    StyleProperty, VerticalAlign,
};
use std::borrow::Cow;
use std::collections::HashMap;
#[cfg(feature = "native")]
use std::path::Path;
use std::sync::Arc;
use swash::scale::{image::Content, outline::Outline, Render, ScaleContext, Source, StrikeWith};
use swash::zeno::{Angle, Command, PathData};
use swash::FontRef;
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, PathBuilder, Pixmap, Stroke, Transform};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rgba8(pub [u8; 4]);

impl From<Color> for Rgba8 {
    fn from(c: Color) -> Self {
        Self([
            (c.red() * 255.0).round() as u8,
            (c.green() * 255.0).round() as u8,
            (c.blue() * 255.0).round() as u8,
            (c.alpha() * 255.0).round() as u8,
        ])
    }
}

impl Rgba8 {
    pub fn to_color(self) -> Color {
        Color::from_rgba8(self.0[0], self.0[1], self.0[2], self.0[3])
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PillStyle {
    pub id: u32,
    pub bg_color: Rgba8,
    pub radius: f32,
    pub pad_x: f32,
    pub pad_top: f32,
    pub pad_bottom: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct BrushMeta {
    pub color: Rgba8,
    pub stroke: Option<(Rgba8, f32)>,
    pub pill: Option<PillStyle>,
    pub italic: bool,
    pub embolden: f32,
}

#[derive(Debug, Clone)]
pub struct PillSpec {
    pub bg_color: Color,
    pub radius: f32,
    pub pad_x: f32,
    pub pad_top: f32,
    pub pad_bottom: f32,
    pub margin_left: f32,
    pub margin_right: f32,
}

#[derive(Debug, Clone)]
pub struct TextSpan {
    pub text: String,
    pub font_family: Option<String>,
    pub font_size: Option<f32>,
    pub color: Color,
    pub letter_spacing: Option<f32>,
    pub stroke: Option<(Color, f32)>,
    pub pill: Option<PillSpec>,
    pub italic: bool,
    pub bold: bool,
    pub apply_lang_spacing: bool,
}

impl TextSpan {
    pub fn new(text: impl Into<String>, color: Color) -> Self {
        Self {
            text: text.into(),
            font_family: None,
            font_size: None,
            color,
            letter_spacing: None,
            stroke: None,
            pill: None,
            italic: false,
            bold: false,
            apply_lang_spacing: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct InlineIconSpec {
    pub pixmap: Arc<Pixmap>,
    pub width: f32,
    pub height: f32,
    pub vertical_align_px: f32,
    pub pad_left: f32,
    pub pad_right: f32,
    pub nobreak_after: bool,
}

#[derive(Debug, Clone)]
pub struct InlineMaskIconSpec {
    pub mask: Arc<Pixmap>,
    pub color: Color,
    pub size: f32,
    pub vertical_align_px: f32,
    pub pad_left: f32,
    pub pad_right: f32,
    pub nobreak_after: bool,
}

#[derive(Debug, Clone)]
pub struct InlineBadgeSpec {
    pub text: String,
    pub bg_color: Color,
    pub fg_color: Color,
    pub opacity: f32,
    pub height: f32,
    pub font_size: f32,
    pub pad_x: f32,
    pub pad_top: f32,
    pub radius: f32,
    pub vertical_align_px: f32,
}

#[derive(Debug, Clone)]
pub enum RichItem {
    Span(TextSpan),
    Icon(InlineIconSpec),
    MaskIcon(InlineMaskIconSpec),
    Badge(InlineBadgeSpec),
    LineBreak,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[allow(dead_code)]
pub enum TextAlign {
    #[default]
    Start,
    Center,
    Right,
}

#[derive(Debug, Clone)]
pub struct TextOptions {
    pub font_family: String,
    pub font_size: f32,
    pub line_height: f32,
    pub normal_line_height: bool,
    pub max_width: Option<f32>,
    pub justify: bool,
    pub align: TextAlign,
    pub is_cjk: bool,
    pub latin_word_spacing: bool,
    pub overflow_wrap_anywhere: bool,
}

impl Default for TextOptions {
    fn default() -> Self {
        Self {
            font_family: "HYWH".to_string(),
            font_size: 40.0,
            line_height: 1.5,
            normal_line_height: false,
            max_width: None,
            justify: false,
            align: TextAlign::Start,
            is_cjk: true,
            latin_word_spacing: false,
            overflow_wrap_anywhere: false,
        }
    }
}

pub struct FontRegistry {
    base_fcx: FontContext,
}

impl Default for FontRegistry {
    fn default() -> Self {
        Self::new_empty()
    }
}

impl FontRegistry {
    pub fn new_empty() -> Self {
        Self {
            base_fcx: FontContext::new(),
        }
    }

    pub fn register_font(&mut self, family: &'static str, bytes: Vec<u8>) {
        let blob = Blob::new(Arc::new(bytes));
        self.base_fcx.collection.register_fonts(
            blob,
            Some(FontInfoOverride {
                family_name: Some(family),
                ..Default::default()
            }),
        );
    }

    #[cfg(feature = "native")]
    pub fn load_from_assets_dir(assets_dir: &Path) -> Self {
        let mut reg = Self::new_empty();
        let hywh_path = assets_dir.join("assets/font/HYWH.ttf");
        if let Ok(bytes) = std::fs::read(&hywh_path) {
            reg.register_font("HYWH", bytes);
        } else {
            tracing::warn!(path = %hywh_path.display(), "HYWH.ttf not found");
        }

        let msyh_path = assets_dir.join("assets/font/msyh.ttc");
        if let Ok(bytes) = std::fs::read(&msyh_path) {
            reg.register_font("MSYH", bytes);
        } else {
            tracing::warn!(path = %msyh_path.display(), "msyh.ttc not found");
        }

        reg
    }

    pub fn new_session(&self) -> TextSession {
        TextSession {
            fcx: self.base_fcx.clone(),
            lcx: LayoutContext::new(),
            scx: ScaleContext::new(),
        }
    }
}

pub struct TextSession {
    fcx: FontContext,
    lcx: LayoutContext<BrushMeta>,
    scx: ScaleContext,
}

#[derive(Debug, Clone)]
enum StoredInlineBox {
    Icon(InlineIconSpec),
    MaskIcon(InlineMaskIconSpec),
    Badge(InlineBadgeSpec, LaidOutBadge),
    Spacer,
}

#[derive(Debug, Clone)]
struct LaidOutBadge {
    width: f32,
    height: f32,
    layout: Layout<BrushMeta>,
    text_y_offset: f32,
}

#[derive(Debug, Clone)]
struct PositionedGlyphItem {
    font: parley::FontData,
    font_size: f32,
    ascent: f32,
    descent: f32,
    glyph_id: u32,
    x: f32,
    baseline: f32,
    advance: f32,
    brush: BrushMeta,
    is_space: bool,
    no_break_before: bool,
    can_justify_before: bool,
}

#[derive(Debug, Clone)]
struct PositionedBoxItem {
    box_id: u64,
    x: f32,
    y: f32,
    width: f32,
    no_break_before: bool,
    nobreak_after: bool,
    can_justify_before: bool,
}

#[derive(Debug, Clone)]
enum LineUnit {
    Glyph(PositionedGlyphItem),
    Box(PositionedBoxItem),
}

impl LineUnit {
    fn shift_x(&mut self, dx: f32) {
        match self {
            LineUnit::Glyph(g) => g.x += dx,
            LineUnit::Box(b) => b.x += dx,
        }
    }

    fn end_x(&self) -> f32 {
        match self {
            LineUnit::Glyph(g) => g.x + g.advance,
            LineUnit::Box(b) => b.x + b.width,
        }
    }

    fn can_justify_before(&self) -> bool {
        match self {
            LineUnit::Glyph(g) => g.can_justify_before && !g.no_break_before,
            LineUnit::Box(b) => b.can_justify_before && !b.no_break_before,
        }
    }
}

#[derive(Debug, Clone)]
struct RenderedLine {
    units: Vec<LineUnit>,
}

pub struct LaidOutText {
    pub width: f32,
    pub height: f32,
    lines: Vec<RenderedLine>,
    inline_boxes: HashMap<u64, StoredInlineBox>,
}

fn is_closing_punct(ch: char) -> bool {
    matches!(
        ch,
        '。' | '，'
            | '、'
            | '；'
            | '：'
            | '？'
            | '！'
            | '）'
            | '」'
            | '』'
            | '】'
            | '》'
            | '〉'
            | '”'
            | '’'
            | '.'
            | ','
            | ';'
            | ':'
            | '?'
            | '!'
            | ')'
            | ']'
            | '%'
    )
}

fn is_opening_punct(ch: char) -> bool {
    matches!(ch, '（' | '「' | '『' | '【' | '《' | '〈' | '“' | '‘' | '(' | '[')
}

fn is_cjk_char(ch: char) -> bool {
    let u = ch as u32;
    (0x4E00..=0x9FFF).contains(&u)
        || (0x3400..=0x4DBF).contains(&u)
        || (0x3000..=0x303F).contains(&u)
        || (0xFF00..=0xFFEF).contains(&u)
}

impl TextSession {
    pub fn layout_rich(&mut self, items: &[RichItem], opts: &TextOptions) -> LaidOutText {
        let mut text = String::new();
        struct StyledRange {
            start: usize,
            end: usize,
            font_family: Option<String>,
            font_size: Option<f32>,
            letter_spacing: Option<f32>,
            brush: BrushMeta,
        }

        let mut ranges: Vec<StyledRange> = Vec::new();
        let mut parley_boxes: Vec<InlineBox> = Vec::new();
        let mut stored_boxes: HashMap<u64, StoredInlineBox> = HashMap::new();
        let mut char_meta: Vec<(bool, bool, bool)> = Vec::new(); // (is_space, can_justify_before, nobreak_before)
        let mut next_box_id = 1_u64;
        let mut next_pill_id = 1_u32;
        let mut pending_nobreak_after = false;

        let push_char_flags =
            |text_slice: &str,
             pending_nb: &mut bool,
             prev_was_open: &mut bool,
             is_latin_word_seg: bool,
             out: &mut Vec<(bool, bool, bool)>| {
                for ch in text_slice.chars() {
                    let is_space = ch == ' ' || ch == '\u{00A0}';
                    let is_close = is_closing_punct(ch);
                    let is_open = is_opening_punct(ch);
                    let nb_before = *pending_nb;
                    *pending_nb = false;
                    let can_justify = if nb_before || *prev_was_open || is_close {
                        false
                    } else if is_space {
                        true
                    } else if is_latin_word_seg && ch.is_ascii_alphanumeric() {
                        false
                    } else {
                        is_cjk_char(ch) || !ch.is_ascii_alphanumeric()
                    };
                    *prev_was_open = is_open;
                    out.push((is_space, can_justify, nb_before));
                }
            };

        let mut prev_was_open = false;

        for item in items {
            match item {
                RichItem::LineBreak => {
                    text.push('\n');
                    char_meta.push((false, false, false));
                    pending_nobreak_after = false;
                    prev_was_open = false;
                }
                RichItem::Span(span) => {
                    let pill = span.pill.as_ref().map(|p| {
                        let id = next_pill_id;
                        next_pill_id += 1;
                        PillStyle {
                            id,
                            bg_color: p.bg_color.into(),
                            radius: p.radius,
                            pad_x: p.pad_x,
                            pad_top: p.pad_top,
                            pad_bottom: p.pad_bottom,
                        }
                    });
                    let fs = span.font_size.unwrap_or(opts.font_size);
                    let pill_margins = span.pill.as_ref().map(|p| {
                        (p.pad_x + p.margin_left, p.pad_x + p.margin_right)
                    });
                    if let Some((pre_w, _)) = pill_margins
                        && pre_w > 0.0 && !span.text.is_empty() {
                            let box_id = next_box_id;
                            next_box_id += 1;
                            let idx = text.len();
                            text.push('\u{FFFC}');
                            let nb_before = pending_nobreak_after;
                            char_meta.push((false, !nb_before && !prev_was_open, nb_before));
                            prev_was_open = false;
                            parley_boxes.push(InlineBox {
                                id: box_id,
                                index: idx,
                                width: pre_w,
                                height: 0.0,
                                baseline: Some(0.0),
                                vertical_align: VerticalAlign::BASELINE,
                            });
                            stored_boxes.insert(box_id, StoredInlineBox::Spacer);
                            text.push('\u{2060}');
                            char_meta.push((false, false, true));
                            pending_nobreak_after = true;
                        }
                    let brush = BrushMeta {
                        color: span.color.into(),
                        stroke: span.stroke.map(|(c, w)| (c.into(), w)),
                        pill,
                        italic: span.italic,
                        embolden: if span.bold { 0.35 } else { 0.0 },
                    };

                    if opts.is_cjk && span.apply_lang_spacing && span.text.contains('·') {
                        // Split around '·' to apply negative margins matching Text.css
                        let parts: Vec<&str> = span.text.split('·').collect();
                        for (idx, part) in parts.iter().enumerate() {
                            if !part.is_empty() {
                                let start = text.len();
                                text.push_str(part);
                                let end = text.len();
                                push_char_flags(
                                    part,
                                    &mut pending_nobreak_after,
                                    &mut prev_was_open,
                                    false,
                                    &mut char_meta,
                                );
                                ranges.push(StyledRange {
                                    start,
                                    end,
                                    font_family: span.font_family.clone(),
                                    font_size: span.font_size,
                                    letter_spacing: span.letter_spacing,
                                    brush: brush.clone(),
                                });
                            }
                            if idx + 1 < parts.len() {
                                let start = text.len();
                                text.push('·');
                                let end = text.len();
                                char_meta.push((false, false, true));
                                ranges.push(StyledRange {
                                    start,
                                    end,
                                    font_family: span.font_family.clone(),
                                    font_size: span.font_size,
                                    letter_spacing: Some(-0.38 * fs),
                                    brush: brush.clone(),
                                });
                                pending_nobreak_after = true;
                            }
                        }
                    } else if !opts.is_cjk && opts.latin_word_spacing && span.apply_lang_spacing {
                        // Split into whitespace & word runs, applying -0.08em letter-spacing to words
                        let mut cur = 0;
                        let s = &span.text;
                        while cur < s.len() {
                            let is_ws = s[cur..].chars().next().unwrap().is_whitespace();
                            let mut next = cur;
                            while next < s.len() {
                                let ch = s[next..].chars().next().unwrap();
                                if ch.is_whitespace() != is_ws {
                                    break;
                                }
                                next += ch.len_utf8();
                            }
                            let seg = if is_ws { " " } else { &s[cur..next] };
                            let start = text.len();
                            text.push_str(seg);
                            let end = text.len();
                            push_char_flags(
                                seg,
                                &mut pending_nobreak_after,
                                &mut prev_was_open,
                                !is_ws,
                                &mut char_meta,
                            );
                            ranges.push(StyledRange {
                                start,
                                end,
                                font_family: span.font_family.clone(),
                                font_size: span.font_size,
                                letter_spacing: if is_ws {
                                    span.letter_spacing
                                } else {
                                    Some(span.letter_spacing.unwrap_or(-0.08 * fs))
                                },
                                brush: brush.clone(),
                            });
                            cur = next;
                        }
                    } else if !span.text.is_empty() {
                        let start = text.len();
                        text.push_str(&span.text);
                        let end = text.len();
                        push_char_flags(
                            &span.text,
                            &mut pending_nobreak_after,
                            &mut prev_was_open,
                            !opts.is_cjk,
                            &mut char_meta,
                        );
                        ranges.push(StyledRange {
                            start,
                            end,
                            font_family: span.font_family.clone(),
                            font_size: span.font_size,
                            letter_spacing: span.letter_spacing,
                            brush,
                        });
                    }
                    if let Some((_, post_w)) = pill_margins
                        && post_w > 0.0 && !span.text.is_empty() {
                            text.push('\u{2060}');
                            char_meta.push((false, false, true));
                            let box_id = next_box_id;
                            next_box_id += 1;
                            let idx = text.len();
                            text.push('\u{FFFC}');
                            char_meta.push((false, false, true));
                            prev_was_open = false;
                            pending_nobreak_after = false;
                            parley_boxes.push(InlineBox {
                                id: box_id,
                                index: idx,
                                width: post_w,
                                height: 0.0,
                                baseline: Some(0.0),
                                vertical_align: VerticalAlign::BASELINE,
                            });
                            stored_boxes.insert(box_id, StoredInlineBox::Spacer);
                        }
                }
                RichItem::Icon(spec) => {
                    let box_id = next_box_id;
                    next_box_id += 1;
                    let idx = text.len();
                    text.push('\u{FFFC}');
                    let total_w = spec.width + spec.pad_left + spec.pad_right;
                    let nb_before = pending_nobreak_after;
                    pending_nobreak_after = spec.nobreak_after;
                    char_meta.push((false, !nb_before && !prev_was_open, nb_before));
                    prev_was_open = false;

                    parley_boxes.push(InlineBox {
                        id: box_id,
                        index: idx,
                        width: total_w,
                        height: spec.height,
                        baseline: Some(spec.height + spec.vertical_align_px),
                        vertical_align: VerticalAlign::BASELINE,
                    });
                    stored_boxes.insert(box_id, StoredInlineBox::Icon(spec.clone()));
                    if spec.nobreak_after {
                        text.push('\u{2060}');
                        char_meta.push((false, false, true));
                    }
                }
                RichItem::MaskIcon(spec) => {
                    let box_id = next_box_id;
                    next_box_id += 1;
                    let idx = text.len();
                    text.push('\u{FFFC}');
                    let total_w = spec.size + spec.pad_left + spec.pad_right;
                    let nb_before = pending_nobreak_after;
                    pending_nobreak_after = spec.nobreak_after;
                    char_meta.push((false, !nb_before && !prev_was_open, nb_before));
                    prev_was_open = false;

                    parley_boxes.push(InlineBox {
                        id: box_id,
                        index: idx,
                        width: total_w,
                        height: spec.size,
                        baseline: Some(spec.size + spec.vertical_align_px),
                        vertical_align: VerticalAlign::BASELINE,
                    });
                    stored_boxes.insert(box_id, StoredInlineBox::MaskIcon(spec.clone()));
                    if spec.nobreak_after {
                        text.push('\u{2060}');
                        char_meta.push((false, false, true));
                    }
                }
                RichItem::Badge(spec) => {
                    let box_id = next_box_id;
                    next_box_id += 1;
                    let badge_layout = self.layout_badge(spec, opts.is_cjk);
                    let total_w = badge_layout.width;
                    let idx = text.len();
                    text.push('\u{FFFC}');
                    let nb_before = pending_nobreak_after;
                    pending_nobreak_after = false;
                    char_meta.push((false, !nb_before && !prev_was_open, nb_before));
                    prev_was_open = false;

                    parley_boxes.push(InlineBox {
                        id: box_id,
                        index: idx,
                        width: total_w,
                        height: spec.height,
                        baseline: Some(spec.height + spec.vertical_align_px),
                        vertical_align: VerticalAlign::BASELINE,
                    });
                    stored_boxes.insert(box_id, StoredInlineBox::Badge(spec.clone(), badge_layout));
                }
            }
        }

        // Build character byte-offset lookup for char_meta
        let mut byte_to_char_idx: HashMap<usize, usize> = HashMap::new();
        for (ci, (bi, _)) in text.char_indices().enumerate() {
            byte_to_char_idx.insert(bi, ci);
        }

        let mut builder = self.lcx.ranged_builder(&mut self.fcx, &text, 1.0, false);
        let default_family = Self::font_family_for(&opts.font_family);
        builder.push_default(default_family);
        builder.push_default(StyleProperty::FontSize(opts.font_size));
        let lh = if opts.normal_line_height {
            LineHeight::MetricsRelative(1.0)
        } else {
            LineHeight::FontSizeRelative(opts.line_height)
        };
        builder.push_default(StyleProperty::LineHeight(lh));
        builder.push_default(StyleProperty::Brush(BrushMeta::default()));
        if opts.overflow_wrap_anywhere {
            builder.push_default(StyleProperty::OverflowWrap(OverflowWrap::Anywhere));
        }

        for r in &ranges {
            if r.start < r.end {
                if let Some(ref fam) = r.font_family {
                    builder.push(Self::font_family_for(fam), r.start..r.end);
                }
                if let Some(fs) = r.font_size {
                    builder.push(StyleProperty::FontSize(fs), r.start..r.end);
                }
                if let Some(ls) = r.letter_spacing {
                    builder.push(StyleProperty::LetterSpacing(ls), r.start..r.end);
                }
                builder.push(StyleProperty::Brush(r.brush.clone()), r.start..r.end);
            }
        }

        for ib in parley_boxes {
            builder.push_inline_box(ib);
        }

        let mut layout: Layout<BrushMeta> = builder.build(&text);
        let parley_align = match opts.align {
            TextAlign::Start => Alignment::Start,
            TextAlign::Center => Alignment::Center,
            TextAlign::Right => Alignment::Right,
        };
        layout.set_alignment(parley_align, AlignmentOptions::default());
        layout.break_all_lines(opts.max_width);

        let mut rendered_lines = Vec::new();
        let mut max_line_width = 0.0_f32;

        for line in layout.lines() {
            let mut units: Vec<LineUnit> = Vec::new();
            let line_text_range = line.text_range();

            // Collect units from line items
            for item in line.items() {
                match item {
                    PositionedLayoutItem::GlyphRun(gr) => {
                        let brush = gr.style().brush.clone();
                        let font = gr.run().font().clone();
                        let font_size = gr.run().font_size();
                        let fm = gr.run().font_metrics();
                        let (ascent, descent) = (fm.ascent, fm.descent);
                        let run_text_range = gr.run().text_range();

                        // Map clusters to positioned glyphs
                        let mut glyph_iter = gr.positioned_glyphs();
                        let mut cluster_byte = run_text_range.start.max(line_text_range.start);
                        // Walk clusters or iterate glyphs with char approximation
                        let mut char_cursor = text[..cluster_byte].chars().count();
                        let mut local_x = gr.offset();

                        for cluster in gr.run().clusters() {
                            let c_range = cluster.text_range();
                            if c_range.start < line_text_range.start
                                || c_range.end > line_text_range.end
                            {
                                continue;
                            }
                            let c_idx = byte_to_char_idx
                                .get(&c_range.start)
                                .copied()
                                .unwrap_or(char_cursor);
                            char_cursor = c_idx + 1;
                            cluster_byte = c_range.end;

                            let (is_sp, can_just, nb_before) = char_meta
                                .get(c_idx)
                                .copied()
                                .unwrap_or((false, false, false));

                            // Note: cluster may have 0 glyphs (e.g. U+2060 word joiner or U+FFFC)
                            let _ = cluster_byte;
                            let _ = (is_sp, can_just, nb_before);
                        }

                        // Fallback straightforward iteration over positioned_glyphs paired with run chars
                        // Since `gr.positioned_glyphs()` aligns 1:1 for almost all Latin/CJK glyphs,
                        // map each glyph back via text slice starting at `run_text_range.start`.
                        let sub = &text[run_text_range.clone()];
                        let mut sub_chars = sub.char_indices();
                        for g in glyph_iter.by_ref() {
                            // Advance sub_chars skipping zero-width joiners if needed
                            let (is_sp, can_just, nb_before) = loop {
                                if let Some((rel_b, ch)) = sub_chars.next() {
                                    if ch == '\u{FFFC}' || ch == '\u{2060}' {
                                        continue;
                                    }
                                    let abs_b = run_text_range.start + rel_b;
                                    let ci = byte_to_char_idx.get(&abs_b).copied().unwrap_or(0);
                                    break char_meta.get(ci).copied().unwrap_or((
                                        ch.is_whitespace(),
                                        false,
                                        false,
                                    ));
                                } else {
                                    break (false, false, false);
                                }
                            };
                            let _ = local_x;
                            local_x = g.x + g.advance;
                            units.push(LineUnit::Glyph(PositionedGlyphItem {
                                font: font.clone(),
                                font_size,
                                ascent,
                                descent,
                                glyph_id: g.id,
                                x: g.x,
                                baseline: g.y,
                                advance: g.advance,
                                brush: brush.clone(),
                                is_space: is_sp,
                                no_break_before: nb_before,
                                can_justify_before: can_just,
                            }));
                        }
                    }
                    PositionedLayoutItem::InlineBox(ib) => {
                        let stored = stored_boxes.get(&ib.id);
                        let nobreak_after = match stored {
                            Some(StoredInlineBox::Icon(s)) => s.nobreak_after,
                            Some(StoredInlineBox::MaskIcon(s)) => s.nobreak_after,
                            _ => false,
                        };
                        let idx_in_text = parley_boxes_index(&stored_boxes, &layout, ib.id);
                        let (can_just, nb_before) = idx_in_text
                            .and_then(|bi| byte_to_char_idx.get(&bi))
                            .and_then(|&ci| char_meta.get(ci))
                            .map(|&(_, cj, nb)| (cj, nb))
                            .unwrap_or((true, false));

                        units.push(LineUnit::Box(PositionedBoxItem {
                            box_id: ib.id,
                            x: ib.x,
                            y: ib.y,
                            width: ib.width,
                            no_break_before: nb_before,
                            nobreak_after,
                            can_justify_before: can_just,
                        }));
                    }
                }
            }

            // Custom CJK + word justification pass
            let should_justify = opts.justify
                && opts.max_width.is_some()
                && matches!(
                    line.break_reason(),
                    BreakReason::Regular | BreakReason::Emergency
                );

            if should_justify {
                let target_w = opts.max_width.unwrap();
                // Trim trailing space advance when measuring line right edge
                let mut content_end = 0.0_f32;
                let mut last_non_space_idx = 0;
                for (i, u) in units.iter().enumerate() {
                    let is_ws = matches!(u, LineUnit::Glyph(g) if g.is_space);
                    if !is_ws {
                        content_end = u.end_x();
                        last_non_space_idx = i + 1;
                    }
                }
                let free_space = target_w - content_end;
                if free_space > 0.5 && free_space < target_w * 0.45 && last_non_space_idx > 1 {
                    let mut gap_indices = Vec::new();
                    for i in 1..last_non_space_idx {
                        let prev_nobreak_after = matches!(
                            &units[i - 1],
                            LineUnit::Box(b) if b.nobreak_after
                        );
                        if !prev_nobreak_after && units[i].can_justify_before() {
                            gap_indices.push(i);
                        }
                    }
                    if !gap_indices.is_empty() {
                        let step = free_space / gap_indices.len() as f32;
                        let mut acc_shift = 0.0_f32;
                        let mut gap_iter = gap_indices.into_iter().peekable();
                        for (i, u) in units.iter_mut().enumerate() {
                            if gap_iter.peek().copied() == Some(i) {
                                acc_shift += step;
                                gap_iter.next();
                            }
                            u.shift_x(acc_shift);
                        }
                    }
                }
            }

            let line_end = units
                .iter()
                .map(|u| u.end_x())
                .fold(0.0_f32, f32::max);
            max_line_width = max_line_width.max(line_end);

            rendered_lines.push(RenderedLine { units });
        }

        let width = if max_line_width > 0.0 {
            max_line_width
        } else {
            layout.width()
        };
        let height = layout.height();

        LaidOutText {
            width,
            height,
            lines: rendered_lines,
            inline_boxes: stored_boxes,
        }
    }

    fn layout_badge(&mut self, spec: &InlineBadgeSpec, is_cjk: bool) -> LaidOutBadge {
        let mut opts = TextOptions {
            font_family: "HYWH".to_string(),
            font_size: spec.font_size,
            line_height: 1.0,
            normal_line_height: false,
            max_width: None,
            justify: false,
            align: TextAlign::Start,
            is_cjk,
            latin_word_spacing: false,
            overflow_wrap_anywhere: false,
        };
        let mut span = TextSpan::new(spec.text.clone(), spec.fg_color);
        span.apply_lang_spacing = false;
        let laid = self.layout_rich(&[RichItem::Span(span)], &opts);
        let _ = &mut opts;

        // Build simple single-line parley layout for painting inside badge
        let mut builder = self
            .lcx
            .ranged_builder(&mut self.fcx, &spec.text, 1.0, true);
        builder.push_default(Self::font_family_for("HYWH"));
        builder.push_default(StyleProperty::FontSize(spec.font_size));
        builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(1.0)));
        builder.push_default(StyleProperty::Brush(BrushMeta {
            color: spec.fg_color.into(),
            ..Default::default()
        }));
        let mut inner_layout: Layout<BrushMeta> = builder.build(&spec.text);
        inner_layout.set_alignment(Alignment::Start, AlignmentOptions::default());
        inner_layout.break_all_lines(None);

        let text_w = laid.width.max(inner_layout.width());
        let width = text_w + spec.pad_x * 2.0;
        let text_y_offset = (spec.height - inner_layout.height()) * 0.5 + spec.pad_top * 0.5;
        LaidOutBadge {
            width,
            height: spec.height,
            layout: inner_layout,
            text_y_offset,
        }
    }

    fn font_family_for<'a>(family: &'a str) -> StyleProperty<'a, BrushMeta> {
        let names: &'static [FontFamilyName<'static>] = match family {
            "MSYH" => &[
                FontFamilyName::Named(Cow::Borrowed("MSYH")),
                FontFamilyName::Named(Cow::Borrowed("HYWH")),
                FontFamilyName::Generic(GenericFamily::SansSerif),
            ],
            "monospace" => &[
                FontFamilyName::Named(Cow::Borrowed("Menlo")),
                FontFamilyName::Named(Cow::Borrowed("Liberation Mono")),
                FontFamilyName::Named(Cow::Borrowed("DejaVu Sans Mono")),
                FontFamilyName::Generic(GenericFamily::Monospace),
                FontFamilyName::Named(Cow::Borrowed("HYWH")),
            ],
            _ => &[
                FontFamilyName::Named(Cow::Borrowed("HYWH")),
                FontFamilyName::Named(Cow::Borrowed("MSYH")),
                FontFamilyName::Generic(GenericFamily::SansSerif),
            ],
        };
        StyleProperty::FontFamily(FontFamily::List(names.into()))
    }

    pub fn paint(&mut self, canvas: &mut Canvas, laid: &LaidOutText, origin_x: f32, origin_y: f32) {
        // Pass 1: per-line pill backgrounds (box-decoration-break: clone)
        for line in &laid.lines {
            let mut active_pill: Option<(PillStyle, f32, f32, f32, f32)> = None;
            let flush_pill =
                |canvas: &mut Canvas, active: &mut Option<(PillStyle, f32, f32, f32, f32)>| {
                    if let Some((pill, min_x, max_x, min_top, max_bot)) = active.take() {
                        let rx = origin_x + min_x - pill.pad_x;
                        let ry = origin_y + min_top - pill.pad_top;
                        let rw = (max_x - min_x) + pill.pad_x * 2.0;
                        let rh = (max_bot - min_top) + pill.pad_top + pill.pad_bottom;
                        canvas.fill_rounded_rect(rx, ry, rw, rh, pill.radius, pill.bg_color.to_color());
                    }
                };

            for unit in &line.units {
                match unit {
                    LineUnit::Glyph(g) => {
                        if let Some(ref pill) = g.brush.pill {
                            let gx0 = g.x;
                            let gx1 = g.x + g.advance;
                            let gt = g.baseline - g.ascent;
                            let gb = g.baseline + g.descent;
                            match &mut active_pill {
                                Some((cur, min_x, max_x, min_t, max_b)) if cur.id == pill.id => {
                                    *min_x = min_x.min(gx0);
                                    *max_x = max_x.max(gx1);
                                    *min_t = min_t.min(gt);
                                    *max_b = max_b.max(gb);
                                }
                                Some(_) => {
                                    flush_pill(canvas, &mut active_pill);
                                    active_pill = Some((pill.clone(), gx0, gx1, gt, gb));
                                }
                                None => {
                                    active_pill = Some((pill.clone(), gx0, gx1, gt, gb));
                                }
                            }
                        } else {
                            flush_pill(canvas, &mut active_pill);
                        }
                    }
                    LineUnit::Box(_) => {
                        flush_pill(canvas, &mut active_pill);
                    }
                }
            }
            flush_pill(canvas, &mut active_pill);
        }

        // Pass 2: glyphs & inline boxes
        for line in &laid.lines {
            for unit in &line.units {
                match unit {
                    LineUnit::Glyph(g) => {
                        self.paint_glyph(
                            canvas,
                            &g.font,
                            g.font_size,
                            g.glyph_id,
                            origin_x + g.x,
                            origin_y + g.baseline,
                            &g.brush,
                        );
                    }
                    LineUnit::Box(b) => {
                        if let Some(stored) = laid.inline_boxes.get(&b.box_id) {
                            let bx = origin_x + b.x;
                            let by = origin_y + b.y;
                            match stored {
                                StoredInlineBox::Icon(spec) => {
                                    canvas.draw_pixmap_rect(
                                        &spec.pixmap,
                                        bx + spec.pad_left,
                                        by,
                                        spec.width,
                                        spec.height,
                                        FitMode::Contain,
                                        1.0,
                                        Transform::identity(),
                                        None,
                                    );
                                }
                                StoredInlineBox::MaskIcon(spec) => {
                                    canvas.draw_alpha_mask_tinted(
                                        &spec.mask,
                                        bx + spec.pad_left,
                                        by,
                                        spec.size,
                                        spec.size,
                                        spec.color,
                                        FitMode::Contain,
                                        Transform::identity(),
                                    );
                                }
                                StoredInlineBox::Badge(spec, badge_laid) => {
                                    let bg = Color::from_rgba(
                                        spec.bg_color.red(),
                                        spec.bg_color.green(),
                                        spec.bg_color.blue(),
                                        spec.bg_color.alpha() * spec.opacity,
                                    )
                                    .unwrap_or(spec.bg_color);
                                    canvas.fill_rounded_rect(
                                        bx,
                                        by,
                                        badge_laid.width,
                                        badge_laid.height,
                                        spec.radius,
                                        bg,
                                    );
                                    // Draw inner text glyphs with opacity
                                    let fg = Color::from_rgba(
                                        spec.fg_color.red(),
                                        spec.fg_color.green(),
                                        spec.fg_color.blue(),
                                        spec.fg_color.alpha() * spec.opacity,
                                    )
                                    .unwrap_or(spec.fg_color);
                                    let brush = BrushMeta {
                                        color: fg.into(),
                                        ..Default::default()
                                    };
                                    for l in badge_laid.layout.lines() {
                                        for item in l.items() {
                                            if let PositionedLayoutItem::GlyphRun(gr) = item {
                                                let font = gr.run().font();
                                                let fs = gr.run().font_size();
                                                for g in gr.positioned_glyphs() {
                                                    self.paint_glyph(
                                                        canvas,
                                                        font,
                                                        fs,
                                                        g.id,
                                                        bx + spec.pad_x + g.x,
                                                        by + badge_laid.text_y_offset + g.y,
                                                        &brush,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                }
                                StoredInlineBox::Spacer => {}
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn draw_stroked_text_centered(
        &mut self,
        canvas: &mut Canvas,
        text: &str,
        font_size: f32,
        center_x: f32,
        center_y: f32,
        fill_color: Color,
        stroke_color: Color,
        stroke_width: f32,
    ) {
        let mut builder = self.lcx.ranged_builder(&mut self.fcx, text, 1.0, true);
        builder.push_default(Self::font_family_for("HYWH"));
        builder.push_default(StyleProperty::FontSize(font_size));
        builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(1.0)));
        builder.push_default(StyleProperty::Brush(BrushMeta::default()));
        let mut layout: Layout<BrushMeta> = builder.build(text);
        layout.set_alignment(Alignment::Start, AlignmentOptions::default());
        layout.break_all_lines(None);

        let w = layout.width();
        let h = layout.height();
        let ox = center_x - w * 0.5;
        let oy = center_y - h * 0.5;

        let stroke_brush = BrushMeta {
            color: fill_color.into(),
            stroke: Some((stroke_color.into(), stroke_width)),
            ..Default::default()
        };
        let fill_brush = BrushMeta {
            color: fill_color.into(),
            stroke: None,
            ..Default::default()
        };

        // Pass 1: stroke behind
        for line in layout.lines() {
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(gr) = item {
                    let font = gr.run().font();
                    let fs = gr.run().font_size();
                    for g in gr.positioned_glyphs() {
                        self.paint_glyph(
                            canvas,
                            font,
                            fs,
                            g.id,
                            ox + g.x,
                            oy + g.y,
                            &stroke_brush,
                        );
                    }
                }
            }
        }
        // Pass 2: crisp fill on top (matches .stroked-text-top over .stroked-text-bottom)
        for line in layout.lines() {
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(gr) = item {
                    let font = gr.run().font();
                    let fs = gr.run().font_size();
                    for g in gr.positioned_glyphs() {
                        self.paint_glyph(
                            canvas,
                            font,
                            fs,
                            g.id,
                            ox + g.x,
                            oy + g.y,
                            &fill_brush,
                        );
                    }
                }
            }
        }
    }

    pub fn draw_simple_transformed(
        &mut self,
        canvas: &mut Canvas,
        text: &str,
        font_family: &str,
        font_size: f32,
        letter_spacing: f32,
        color: Color,
        italic: bool,
        transform: Transform,
    ) {
        let mut builder = self.lcx.ranged_builder(&mut self.fcx, text, 1.0, true);
        builder.push_default(Self::font_family_for(font_family));
        builder.push_default(StyleProperty::FontSize(font_size));
        builder.push_default(StyleProperty::LetterSpacing(letter_spacing));
        builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(1.0)));
        builder.push_default(StyleProperty::Brush(BrushMeta::default()));
        let mut layout: Layout<BrushMeta> = builder.build(text);
        layout.set_alignment(Alignment::Start, AlignmentOptions::default());
        layout.break_all_lines(None);

        let w = layout.width();
        let h = layout.height();
        let ox = -w * 0.5;
        let oy = -h * 0.5;

        // Render into a tiny temporary pixmap centered at (0, 0) and composite with transform
        let pad = (font_size * 0.6).ceil() as u32;
        let tw = (w.ceil() as u32 + pad * 2).max(1);
        let th = (h.ceil() as u32 + pad * 2).max(1);
        let mut tmp = Canvas::new(tw, th);
        let brush = BrushMeta {
            color: color.into(),
            italic,
            ..Default::default()
        };
        for line in layout.lines() {
            for item in line.items() {
                if let PositionedLayoutItem::GlyphRun(gr) = item {
                    let font = gr.run().font();
                    let fs = gr.run().font_size();
                    for g in gr.positioned_glyphs() {
                        self.paint_glyph(
                            &mut tmp,
                            font,
                            fs,
                            g.id,
                            pad as f32 + g.x,
                            pad as f32 + g.y,
                            &brush,
                        );
                    }
                }
            }
        }
        let paint = tiny_skia::PixmapPaint {
            quality: tiny_skia::FilterQuality::Bilinear,
            ..Default::default()
        };
        let tf = transform.pre_translate(ox - pad as f32, oy - pad as f32);
        canvas
            .pixmap
            .draw_pixmap(0, 0, tmp.pixmap.as_ref(), &paint, tf, None);
    }

    fn paint_glyph(
        &mut self,
        canvas: &mut Canvas,
        font: &parley::FontData,
        font_size: f32,
        glyph_id: u32,
        x: f32,
        baseline: f32,
        brush: &BrushMeta,
    ) {
        let Some(font_ref) = FontRef::from_index(font.data.as_ref(), font.index as usize) else {
            return;
        };
        let Ok(gid) = u16::try_from(glyph_id) else {
            return;
        };

        let mut scaler = self
            .scx
            .builder(font_ref)
            .size(font_size)
            .hint(!brush.italic && brush.stroke.is_none())
            .build();

        if let Some((stroke_rgba, stroke_w)) = brush.stroke
            && let Some(outline) = scaler.scale_outline(gid)
                && let Some(path) = outline_to_path(&outline, x, baseline) {
                    let mut sp = Paint::default();
                    sp.set_color(stroke_rgba.to_color());
                    sp.anti_alias = true;
                    let stroke = Stroke {
                        width: stroke_w,
                        line_cap: LineCap::Round,
                        line_join: LineJoin::Round,
                        ..Stroke::default()
                    };
                    canvas
                        .pixmap
                        .stroke_path(&path, &sp, &stroke, Transform::identity(), None);

                    let mut fp = Paint::default();
                    fp.set_color(brush.color.to_color());
                    fp.anti_alias = true;
                    canvas
                        .pixmap
                        .fill_path(&path, &fp, FillRule::Winding, Transform::identity(), None);
                    return;
                }

        let x_int = x.floor() as i32;
        let y_int = baseline.round() as i32;
        let x_frac = x - x_int as f32;

        let sources = [
            Source::ColorOutline(0),
            Source::ColorBitmap(StrikeWith::BestFit),
            Source::Outline,
        ];
        let mut render = Render::new(&sources);
        render
            .offset(swash::zeno::Vector::new(x_frac, 0.0))
            .embolden(brush.embolden)
            .transform(if brush.italic {
                Some(swash::zeno::Transform::skew(
                    Angle::from_degrees(12.4),
                    Angle::from_degrees(0.0),
                ))
            } else {
                None
            });

        if let Some(img) = render.render(&mut scaler, gid) {
            let gw = img.placement.width as i32;
            let gh = img.placement.height as i32;
            if gw <= 0 || gh <= 0 {
                return;
            }
            let dst_x0 = x_int + img.placement.left;
            let dst_y0 = y_int - img.placement.top;
            blit_glyph_image(canvas, &img.data, img.content, gw, gh, dst_x0, dst_y0, brush.color);
        }
    }
}

fn parley_boxes_index(
    _stored: &HashMap<u64, StoredInlineBox>,
    layout: &Layout<BrushMeta>,
    box_id: u64,
) -> Option<usize> {
    layout
        .inline_boxes()
        .find(|b| b.id == box_id)
        .map(|b| b.index)
}

fn outline_to_path(outline: &Outline, ox: f32, oy: f32) -> Option<tiny_skia::Path> {
    let mut pb = PathBuilder::new();
    let mut has_cmd = false;
    for cmd in outline.path().commands() {
        has_cmd = true;
        match cmd {
            Command::MoveTo(p) => pb.move_to(ox + p.x, oy - p.y),
            Command::LineTo(p) => pb.line_to(ox + p.x, oy - p.y),
            Command::QuadTo(c, p) => pb.quad_to(ox + c.x, oy - c.y, ox + p.x, oy - p.y),
            Command::CurveTo(c1, c2, p) => {
                pb.cubic_to(ox + c1.x, oy - c1.y, ox + c2.x, oy - c2.y, ox + p.x, oy - p.y)
            }
            Command::Close => pb.close(),
        }
    }
    if has_cmd {
        pb.finish()
    } else {
        None
    }
}

fn blit_glyph_image(
    canvas: &mut Canvas,
    data: &[u8],
    content: Content,
    gw: i32,
    gh: i32,
    dst_x0: i32,
    dst_y0: i32,
    color: Rgba8,
) {
    let cw = canvas.pixmap.width() as i32;
    let ch = canvas.pixmap.height() as i32;
    let dst = canvas.pixmap.data_mut();
    let cr = color.0[0] as u32;
    let cg = color.0[1] as u32;
    let cb = color.0[2] as u32;
    let ca = color.0[3] as u32;

    match content {
        Content::Mask => {
            for sy in 0..gh {
                let dy = dst_y0 + sy;
                if dy < 0 || dy >= ch {
                    continue;
                }
                for sx in 0..gw {
                    let dx = dst_x0 + sx;
                    if dx < 0 || dx >= cw {
                        continue;
                    }
                    let cov = data[(sy * gw + sx) as usize] as u32;
                    if cov == 0 {
                        continue;
                    }
                    let sa = (cov * ca + 127) / 255;
                    if sa == 0 {
                        continue;
                    }
                    let idx = ((dy * cw + dx) * 4) as usize;
                    let sr = (cr * sa + 127) / 255;
                    let sg = (cg * sa + 127) / 255;
                    let sb = (cb * sa + 127) / 255;
                    let inv_a = 255 - sa;
                    dst[idx] = (sr + (dst[idx] as u32 * inv_a + 127) / 255).min(255) as u8;
                    dst[idx + 1] = (sg + (dst[idx + 1] as u32 * inv_a + 127) / 255).min(255) as u8;
                    dst[idx + 2] = (sb + (dst[idx + 2] as u32 * inv_a + 127) / 255).min(255) as u8;
                    dst[idx + 3] = (sa + (dst[idx + 3] as u32 * inv_a + 127) / 255).min(255) as u8;
                }
            }
        }
        Content::Color => {
            for sy in 0..gh {
                let dy = dst_y0 + sy;
                if dy < 0 || dy >= ch {
                    continue;
                }
                for sx in 0..gw {
                    let dx = dst_x0 + sx;
                    if dx < 0 || dx >= cw {
                        continue;
                    }
                    let sidx = ((sy * gw + sx) * 4) as usize;
                    let sa = (data[sidx + 3] as u32 * ca + 127) / 255;
                    if sa == 0 {
                        continue;
                    }
                    let sr = (data[sidx] as u32 * sa + 127) / 255;
                    let sg = (data[sidx + 1] as u32 * sa + 127) / 255;
                    let sb = (data[sidx + 2] as u32 * sa + 127) / 255;
                    let idx = ((dy * cw + dx) * 4) as usize;
                    let inv_a = 255 - sa;
                    dst[idx] = (sr + (dst[idx] as u32 * inv_a + 127) / 255).min(255) as u8;
                    dst[idx + 1] = (sg + (dst[idx + 1] as u32 * inv_a + 127) / 255).min(255) as u8;
                    dst[idx + 2] = (sb + (dst[idx + 2] as u32 * inv_a + 127) / 255).min(255) as u8;
                    dst[idx + 3] = (sa + (dst[idx + 3] as u32 * inv_a + 127) / 255).min(255) as u8;
                }
            }
        }
        Content::SubpixelMask => {
            for sy in 0..gh {
                let dy = dst_y0 + sy;
                if dy < 0 || dy >= ch {
                    continue;
                }
                for sx in 0..gw {
                    let dx = dst_x0 + sx;
                    if dx < 0 || dx >= cw {
                        continue;
                    }
                    let sidx = ((sy * gw + sx) * 4) as usize;
                    let cov = ((data[sidx] as u32 + data[sidx + 1] as u32 + data[sidx + 2] as u32)
                        + 1)
                        / 3;
                    if cov == 0 {
                        continue;
                    }
                    let sa = (cov * ca + 127) / 255;
                    let idx = ((dy * cw + dx) * 4) as usize;
                    let sr = (cr * sa + 127) / 255;
                    let sg = (cg * sa + 127) / 255;
                    let sb = (cb * sa + 127) / 255;
                    let inv_a = 255 - sa;
                    dst[idx] = (sr + (dst[idx] as u32 * inv_a + 127) / 255).min(255) as u8;
                    dst[idx + 1] = (sg + (dst[idx + 1] as u32 * inv_a + 127) / 255).min(255) as u8;
                    dst[idx + 2] = (sb + (dst[idx + 2] as u32 * inv_a + 127) / 255).min(255) as u8;
                    dst[idx + 3] = (sa + (dst[idx + 3] as u32 * inv_a + 127) / 255).min(255) as u8;
                }
            }
        }
    }
}

#[allow(dead_code)]
fn _keep_rounded_rect_imported() {
    let _ = rounded_rect_path(0.0, 0.0, 1.0, 1.0, [0.0; 4]);
}
