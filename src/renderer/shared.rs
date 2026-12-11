use crate::assets::{ImageKey, ImageMap};
use crate::constants::{
    description_icon_image, tag_image_path, version_replace_str, DescriptionIconDef,
};
use crate::gfx::{
    hex_color, rem, FontRegistry, InlineBadgeSpec, InlineIconSpec, InlineMaskIconSpec,
    PillStyle, RichItem, TextAlign, TextOptions, TextSpan,
};
use crate::gfx::text::{LaidOutText, PillSpec, TextSession};
use crate::model::{
    AllRawData, CodeAnalyzerResult, DescriptionToken, ImageSource, Language, RenderOptions,
    TokenStyle,
};
use crate::parser::{remap_color, RenderContext};
use std::collections::HashMap;
use std::sync::Arc;
use tiny_skia::{Color, Pixmap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DescriptionParent {
    Skill,
    ActionCard,
    Keyword,
}

pub struct RenderEnv<'a> {
    pub options: &'a RenderOptions,
    pub data: &'a AllRawData,
    pub ctx: &'a RenderContext<'a>,
    pub images: &'a ImageMap,
    pub code_index: HashMap<i64, &'a CodeAnalyzerResult>,
    pub text: TextSession,
}

impl<'a> RenderEnv<'a> {
    pub fn new(
        options: &'a RenderOptions,
        data: &'a AllRawData,
        ctx: &'a RenderContext<'a>,
        images: &'a ImageMap,
        code_results: Option<&'a [CodeAnalyzerResult]>,
        fonts: &FontRegistry,
    ) -> Self {
        let code_index = code_results
            .unwrap_or(&[])
            .iter()
            .map(|r| (r.id, r))
            .collect();
        Self {
            options,
            data,
            ctx,
            images,
            code_index,
            text: fonts.new_session(),
        }
    }

    pub fn get_local(&self, rel: &str) -> Option<Arc<Pixmap>> {
        self.images.get(&ImageKey::Local(rel.to_string())).cloned()
    }

    pub fn get_source(&self, src: &ImageSource) -> Option<Arc<Pixmap>> {
        let key: ImageKey = src.into();
        self.images.get(&key).cloned()
    }

    pub fn is_cjk(&self) -> bool {
        self.options.language.is_cjk()
    }

    pub fn format_version_text(&self) -> Option<String> {
        let version = self.options.version.as_str();
        if !version.starts_with('v') {
            return None;
        }
        let mut raw = &version[1..];
        if let Some(stripped) = raw.strip_suffix("-beta") {
            raw = stripped;
        }
        let mut parts = raw.split('.');
        let major = parts.next().unwrap_or("0");
        let minor = parts.next().unwrap_or("0");
        let patch_num = parts.next().and_then(|p| p.parse::<i32>().ok()).unwrap_or(0);
        let is_beta = patch_num >= 50;
        let minor_num = minor.parse::<i32>().unwrap_or(0);
        let main_raw = if is_beta {
            format!("{}.{}", major, minor_num + 1)
        } else {
            format!("{major}.{minor}")
        };
        let main_text = version_replace_str(&main_raw, self.options.language)
            .map(|s| s.to_string())
            .unwrap_or(main_raw);
        Some(if is_beta {
            format!(" Beta {main_text} v{}", patch_num - 49)
        } else {
            main_text
        })
    }

    pub fn format_page_title(&self) -> Option<String> {
        let version = self.options.version.as_str();
        if !version.starts_with('v') {
            return None;
        }
        let mut raw = &version[1..];
        if let Some(stripped) = raw.strip_suffix("-beta") {
            raw = stripped;
        }
        let mut parts = raw.split('.');
        let major = parts.next().unwrap_or("0");
        let minor = parts.next().unwrap_or("0");
        let patch_num = parts.next().and_then(|p| p.parse::<i32>().ok()).unwrap_or(0);
        let is_beta = patch_num >= 50;
        let minor_num = minor.parse::<i32>().unwrap_or(0);
        let main_raw = if is_beta {
            format!("{}.{}", major, minor_num + 1)
        } else {
            format!("{major}.{minor}")
        };
        let main_text = version_replace_str(&main_raw, self.options.language)
            .map(|s| s.to_string())
            .unwrap_or(main_raw);
        match self.options.mode {
            crate::model::RenderMode::VersionedActionCards => Some(match self.options.language {
                Language::CHS => format!("{main_text}版本新增行动牌"),
                Language::EN => format!("Action Cards added in {main_text}"),
            }),
            crate::model::RenderMode::BalanceAdjustment => Some(match self.options.language {
                Language::CHS => format!("{main_text}版本平衡性调整"),
                Language::EN => format!("Balance Adjustment in {main_text}"),
            }),
            _ => None,
        }
    }

    pub fn build_title_with_badges(
        &self,
        title: &str,
        id: i64,
        since_version: Option<&str>,
        text_color: Color,
        badge_vertical_align_px: f32,
    ) -> Vec<RichItem> {
        let mut items = vec![RichItem::Span(TextSpan::new(title, text_color))];
        let make_badge = |label: String| {
            RichItem::Badge(InlineBadgeSpec {
                text: label,
                bg_color: hex_color("#cab5a1"),
                fg_color: hex_color("#fefef4"),
                opacity: 0.5,
                height: rem(2.5),
                font_size: rem(2.0),
                pad_x: rem(1.0),
                pad_top: rem(0.15),
                radius: rem(0.25),
                vertical_align_px: badge_vertical_align_px,
            })
        };
        if self.options.display_id {
            let mut sp = TextSpan::new(" ", text_color);
            sp.apply_lang_spacing = false;
            items.push(RichItem::Span(sp));
            items.push(make_badge(format!("ID: {id}")));
        }
        if self.options.debug
            && let Some(sv) = since_version {
                let mut sp = TextSpan::new(" ", text_color);
                sp.apply_lang_spacing = false;
                items.push(RichItem::Span(sp));
                items.push(make_badge(format!("from: {sv}")));
            }
        items
    }

    pub fn description_to_rich_items(
        &self,
        tokens: &[DescriptionToken],
        base_font_size: f32,
        base_color: Color,
        parent: DescriptionParent,
    ) -> Vec<RichItem> {
        let mut items = Vec::new();
        for tok in tokens {
            match tok {
                DescriptionToken::Plain { text, style, color } => {
                    let text_col = remap_color(color.as_deref(), false)
                        .map(|h| hex_color(&h))
                        .unwrap_or_else(|| match style {
                            TokenStyle::Light => hex_color("#9d918c"),
                            TokenStyle::Strong => hex_color("#aa8d76"),
                            TokenStyle::Dimmed | TokenStyle::Normal => base_color,
                        });
                    let stroke = if *style == TokenStyle::Dimmed {
                        let out_col = remap_color(color.as_deref(), true)
                            .map(|h| hex_color(&h))
                            .unwrap_or_else(|| hex_color("#9d918c"));
                        Some((out_col, base_font_size * 0.025))
                    } else {
                        None
                    };
                    let mut span = TextSpan::new(text.clone(), text_col);
                    span.stroke = stroke;
                    items.push(RichItem::Span(span));
                }
                DescriptionToken::BoxedKeyword { text } => {
                    let mut span = TextSpan::new(text.clone(), hex_color("#fefef4"));
                    span.pill = Some(PillSpec {
                        bg_color: hex_color("#b3a5a5"),
                        radius: 12.0,
                        pad_x: 16.0,
                        pad_top: 4.0,
                        pad_bottom: 2.0,
                        margin_left: 0.0,
                        margin_right: 12.0,
                    });
                    items.push(RichItem::Span(span));
                    // 12px margin-right approximated when followed by text
                }
                DescriptionToken::HiddenKeyword { .. } => {}
                DescriptionToken::LineBreak => {
                    items.push(RichItem::LineBreak);
                }
                DescriptionToken::Errored { text } => {
                    let mut span = TextSpan::new(text.clone(), hex_color("#d75959"));
                    span.font_family = Some("MSYH".to_string());
                    span.font_size = Some(base_font_size * 0.8);
                    span.bold = true;
                    span.pill = Some(PillSpec {
                        bg_color: hex_color("#1f1f1f"),
                        radius: base_font_size * 0.2,
                        pad_x: base_font_size * 0.25,
                        pad_top: 0.0,
                        pad_bottom: base_font_size * 0.05,
                        margin_left: 2.0,
                        margin_right: 2.0,
                    });
                    items.push(RichItem::Span(span));
                }
                DescriptionToken::Reference {
                    ref_type,
                    id,
                    override_style,
                    manual_color,
                } => {
                    let label = self
                        .ctx
                        .names
                        .get(id)
                        .cloned()
                        .unwrap_or_else(|| format!("#{id}"));

                    let is_pill = match parent {
                        DescriptionParent::Skill => ref_type == "C" || ref_type == "S",
                        DescriptionParent::ActionCard => ref_type == "C",
                        DescriptionParent::Keyword => false,
                    };

                    let default_col = match parent {
                        DescriptionParent::Keyword if ref_type == "C" => hex_color("#aa8d76"),
                        DescriptionParent::ActionCard if ref_type == "A" || ref_type == "S" => {
                            manual_color
                                .as_deref()
                                .map(hex_color)
                                .unwrap_or(base_color)
                        }
                        _ if is_pill => hex_color("#716864"),
                        _ => base_color,
                    };

                    let final_col = match override_style {
                        Some(TokenStyle::Light) => hex_color("#9d918c"),
                        Some(TokenStyle::Strong) => hex_color("#aa8d76"),
                        Some(TokenStyle::Dimmed) => default_col,
                        _ => default_col,
                    };

                    let stroke = if *override_style == Some(TokenStyle::Dimmed) {
                        Some((hex_color("#9d918c"), base_font_size * 0.025))
                    } else {
                        None
                    };

                    let mut span = TextSpan::new(label, final_col);
                    span.stroke = stroke;
                    if is_pill {
                        span.pill = Some(PillSpec {
                            bg_color: hex_color("#f0eadd"),
                            radius: 12.0,
                            pad_x: 10.0,
                            pad_top: 4.0,
                            pad_bottom: 2.0,
                            margin_left: 2.0,
                            margin_right: 2.0,
                        });
                    }
                    items.push(RichItem::Span(span));
                }
                DescriptionToken::Icon { id, override_style } => {
                    if let Some(def) = description_icon_image(*id) {
                        match def {
                            DescriptionIconDef::Image(rel) => {
                                if let Some(pm) = self.get_local(rel) {
                                    let aspect = pm.height() as f32 / pm.width().max(1) as f32;
                                    let w = 1.2 * base_font_size;
                                    let h = w * aspect;
                                    items.push(RichItem::Icon(InlineIconSpec {
                                        pixmap: pm,
                                        width: w,
                                        height: h,
                                        vertical_align_px: -0.20 * base_font_size,
                                        pad_left: 0.04 * base_font_size,
                                        pad_right: 0.08 * base_font_size,
                                        nobreak_after: true,
                                    }));
                                }
                            }
                            DescriptionIconDef::TagIcon(tag) => {
                                if let Some(rel) = tag_image_path(tag)
                                    && let Some(pm) = self.get_local(&rel) {
                                        let col = match override_style {
                                            Some(TokenStyle::Light) => hex_color("#9d918c"),
                                            Some(TokenStyle::Strong) => hex_color("#aa8d76"),
                                            _ => base_color,
                                        };
                                        items.push(RichItem::MaskIcon(InlineMaskIconSpec {
                                            mask: pm,
                                            color: col,
                                            size: 1.2 * base_font_size,
                                            vertical_align_px: -0.18 * base_font_size,
                                            pad_left: 0.02 * base_font_size,
                                            pad_right: 0.06 * base_font_size,
                                            nobreak_after: false,
                                        }));
                                    }
                            }
                        }
                    }
                }
            }
        }
        items
    }

    pub fn layout_text_simple(
        &mut self,
        text: &str,
        font_size: f32,
        line_height: f32,
        color: Color,
        max_width: Option<f32>,
        justify: bool,
        latin_word_spacing: bool,
    ) -> LaidOutText {
        let items = vec![RichItem::Span(TextSpan::new(text, color))];
        let opts = TextOptions {
            font_family: "HYWH".to_string(),
            font_size,
            line_height,
            normal_line_height: false,
            max_width,
            justify,
            align: TextAlign::Start,
            is_cjk: self.is_cjk(),
            latin_word_spacing,
            overflow_wrap_anywhere: false,
        };
        self.text.layout_rich(&items, &opts)
    }

    pub fn layout_text_normal_lh(
        &mut self,
        text: &str,
        font_size: f32,
        color: Color,
        max_width: Option<f32>,
        justify: bool,
        latin_word_spacing: bool,
    ) -> LaidOutText {
        let items = vec![RichItem::Span(TextSpan::new(text, color))];
        let opts = TextOptions {
            font_family: "HYWH".to_string(),
            font_size,
            line_height: 1.0,
            normal_line_height: true,
            max_width,
            justify,
            align: TextAlign::Start,
            is_cjk: self.is_cjk(),
            latin_word_spacing,
            overflow_wrap_anywhere: false,
        };
        self.text.layout_rich(&items, &opts)
    }

    pub fn layout_rich(
        &mut self,
        items: &[RichItem],
        font_size: f32,
        line_height: f32,
        max_width: Option<f32>,
        justify: bool,
        latin_word_spacing: bool,
    ) -> LaidOutText {
        let opts = TextOptions {
            font_family: "HYWH".to_string(),
            font_size,
            line_height,
            normal_line_height: false,
            max_width,
            justify,
            align: TextAlign::Start,
            is_cjk: self.is_cjk(),
            latin_word_spacing,
            overflow_wrap_anywhere: false,
        };
        self.text.layout_rich(items, &opts)
    }
}

#[allow(dead_code)]
fn _keep_pill_style_used() {
    let _ = std::mem::size_of::<PillStyle>();
}
