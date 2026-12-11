use crate::constants::{
    adventure_place_additional_desc, children_config, damage_keyword_id, element_tag_to_keyword_id,
    is_shown_keyword, keyword_color, related_entities, BOLD_COLOR,
};
use crate::model::{
    AllRawData, CharacterRawData, CodeAnalyzerResult, DescriptionToken, EntityRawData,
    KeywordRawData, Language, ParsedActionCard, ParsedCharacter, ParsedChild, ParsedDescription,
    ParsedEntity, ParsedKeyword, ParsedSkill, PlayCost, SkillRawData, TokenStyle,
};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

static RE_UNWRAP_WHITE_REF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<color=#FFFFFFFF>(\$\[[ACSK]\d+\])</color>").unwrap());
static RE_COLOR_OPEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<color=#([0-9A-Fa-f]{8})>").unwrap());
static RE_BOXED_KW: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\$\[K(3|4)\](?::\s|：)(\d+)").unwrap());
static RE_LBRACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[（(]").unwrap());
static RE_RBRACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[）)]").unwrap());
static RE_BR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\\n)+").unwrap());
static RE_KEY_TMPL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\{(.*?)\}").unwrap());
static RE_SPRITE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{SPRITE_PRESET#(\d+)\}").unwrap());
static RE_REF: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\[(.*?)\]").unwrap());
static RE_PREPARE_REF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\$\[S(\d{5}|\d{7})\]").unwrap());

#[derive(Debug, Clone)]
pub enum MappedObject {
    Skill(SkillRawData),
    Entity(EntityRawData),
}

impl MappedObject {
    pub fn id(&self) -> i64 {
        match self {
            MappedObject::Skill(s) => s.id,
            MappedObject::Entity(e) => e.id,
        }
    }

    pub fn is_skill(&self) -> bool {
        match self {
            MappedObject::Skill(s) => s.skill_type.starts_with("GCG_SKILL_TAG_"),
            MappedObject::Entity(e) => e.entity_type.starts_with("GCG_SKILL_TAG_"),
        }
    }
}

pub struct RenderContext<'a> {
    pub language: Language,
    pub skills: Vec<SkillRawData>,
    pub keywords: &'a [KeywordRawData],
    pub generic_entities: &'a [EntityRawData],
    pub sup_ids: Vec<i64>,
    pub names: HashMap<i64, String>,
    pub character_to_element_keyword_id_map: HashMap<i64, i64>,
    pub keyword_to_entity_map: HashMap<i64, MappedObject>,
    pub prepare_skill_to_entity_map: HashMap<i64, EntityRawData>,
    pub skill_buff_icons: HashMap<i64, String>,
}

pub fn create_render_context<'a>(
    data: &'a AllRawData,
    language: Language,
) -> RenderContext<'a> {
    let mut skills = Vec::new();
    for c in &data.characters {
        skills.extend(c.skills.iter().cloned());
    }
    for e in &data.entities {
        skills.extend(e.skills.iter().cloned());
    }

    let mut names = HashMap::new();
    for e in &data.entities {
        names.insert(e.id, e.name.clone());
    }
    for c in &data.characters {
        names.insert(c.id, c.name.clone());
    }
    for s in &skills {
        names.insert(s.id, s.name.clone());
    }

    let mut character_to_element_keyword_id_map = HashMap::new();
    for ch in &data.characters {
        let elem_kw = ch
            .tags
            .iter()
            .find_map(|t| element_tag_to_keyword_id(t))
            .unwrap_or(310);
        character_to_element_keyword_id_map.insert(ch.id, elem_kw);
        for sk in &ch.skills {
            character_to_element_keyword_id_map.insert(sk.id, elem_kw);
        }
    }

    let mut keyword_to_entity_map = HashMap::new();
    for k in &data.keywords {
        if !k.name.is_empty() && k.id < -1000 {
            if let Some(sk) = skills.iter().find(|s| s.name == k.name) {
                keyword_to_entity_map.insert(-k.id, MappedObject::Skill(sk.clone()));
            } else if let Some(ent) = data.entities.iter().find(|e| e.name == k.name) {
                keyword_to_entity_map.insert(-k.id, MappedObject::Entity(ent.clone()));
            }
        }
    }

    let mut prepare_skill_to_entity_map = HashMap::new();
    for ent in &data.entities {
        if ent.tags.iter().any(|t| t == "GCG_TAG_PREPARE_SKILL") {
            for cap in RE_PREPARE_REF.captures_iter(&ent.raw_description) {
                if let Ok(id) = cap[1].parse::<i64>() {
                    prepare_skill_to_entity_map.insert(id, ent.clone());
                }
            }
        }
    }

    RenderContext {
        language,
        skills,
        keywords: &data.keywords,
        generic_entities: &data.entities,
        sup_ids: Vec::new(),
        names,
        character_to_element_keyword_id_map,
        keyword_to_entity_map,
        prepare_skill_to_entity_map,
        skill_buff_icons: HashMap::new(),
    }
}

pub fn remap_color(color: Option<&str>, outline: bool) -> Option<String> {
    let raw = color?;
    let mapped = match raw.to_ascii_uppercase().as_str() {
        "#99FFFFFF" => Some(("#63bacd", "#68c4d9")),
        "#80C0FFFF" => Some(("#488ccb", "#4c95d9")),
        "#FF9999FF" => Some(("#d6684b", "#e06e4f")),
        "#FFACFFFF" => Some(("#917ce8", "#967ff0")),
        "#80FFD7FF" => Some(("#5ca8a6", "#68bdba")),
        "#FFE699FF" => Some(("#d29d5d", "#dba460")),
        "#7EC236FF" => Some(("#88b750", "#97c959")),
        _ => None,
    };
    Some(match mapped {
        Some((text_c, out_c)) => (if outline { out_c } else { text_c }).to_string(),
        None => raw.to_string(),
    })
}

fn json_value_to_string(val: &serde_json::Value) -> String {
    match val {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::Bool(b) => b.to_string(),
        _ => String::new(),
    }
}

fn is_json_truthy(val: &serde_json::Value) -> bool {
    match val {
        serde_json::Value::Null => false,
        serde_json::Value::Bool(b) => *b,
        serde_json::Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
        serde_json::Value::String(s) => !s.is_empty(),
        serde_json::Value::Array(_) | serde_json::Value::Object(_) => true,
    }
}

#[derive(Debug, Clone, Copy)]
struct ColorInfo {
    raw_color_idx: usize,
    is_bold: bool,
    is_condition_bold: bool,
    start_token_idx: usize,
}

#[derive(Debug, Clone, Copy)]
struct ParenthesisInfo {
    after_br: bool,
}

pub fn parse_description(
    ctx: &RenderContext<'_>,
    raw_description: &str,
    key_map: &HashMap<String, serde_json::Value>,
    ignore_parentheses: bool,
) -> ParsedDescription {
    let s1 = RE_UNWRAP_WHITE_REF.replace_all(raw_description, "$1");
    let s2 = RE_COLOR_OPEN.replace_all(&s1, "###COLOR#$1###");
    let s3 = s2.replace("</color>", "###/COLOR###");
    let s4 = RE_BOXED_KW.replace_all(&s3, "###BOXED#$1#$2###");
    let s5 = RE_LBRACE.replace_all(&s4, "###LBRACE###（");
    let s6 = RE_RBRACE.replace_all(&s5, "）###RBRACE###");
    let s7 = RE_BR.replace_all(&s6, "###BR###");
    let s8 = RE_KEY_TMPL.replace_all(&s7, |caps: &regex::Captures| {
        let key = &caps[1];
        key_map
            .get(key)
            .map(json_value_to_string)
            .unwrap_or_default()
    });
    let s9 = RE_SPRITE.replace_all(&s8, "###SPRITE#$1###");
    let s10 = RE_REF.replace_all(&s9, "###REF#$1###");

    let mut result: Vec<DescriptionToken> = Vec::new();
    let mut color_strings: Vec<String> = Vec::new();
    let mut colors: Vec<ColorInfo> = Vec::new();
    let mut parentheses: Vec<ParenthesisInfo> = Vec::new();

    for text in s10.split("###") {
        let root_color = colors.first().copied();
        let current_color = colors.last().copied();
        let root_paren = parentheses.first().copied();
        let color_opt = current_color.and_then(|c| {
            if c.is_bold {
                None
            } else {
                Some(color_strings[c.raw_color_idx].clone())
            }
        });

        let override_style = if root_paren.is_some_and(|p| p.after_br) {
            Some(TokenStyle::Light)
        } else if root_color.is_some_and(|c| c.is_condition_bold) {
            Some(TokenStyle::Dimmed)
        } else if root_color.is_some_and(|c| c.is_bold) {
            Some(TokenStyle::Strong)
        } else {
            None
        };
        let current_style = override_style.unwrap_or(TokenStyle::Normal);

        if text == "BR" {
            result.push(DescriptionToken::LineBreak);
        } else if text == "LBRACE" {
            if !ignore_parentheses {
                let after_br = matches!(
                    result.last(),
                    Some(DescriptionToken::LineBreak | DescriptionToken::BoxedKeyword { .. })
                );
                parentheses.push(ParenthesisInfo { after_br });
            }
        } else if text == "RBRACE" {
            if !ignore_parentheses {
                parentheses.pop();
            }
        } else if let Some(hex) = text.strip_prefix("COLOR#") {
            let raw_color = format!("#{}", hex);
            let is_bold = raw_color.eq_ignore_ascii_case(BOLD_COLOR);
            let idx = color_strings.len();
            color_strings.push(raw_color);
            colors.push(ColorInfo {
                raw_color_idx: idx,
                is_bold,
                is_condition_bold: false,
                start_token_idx: result.len(),
            });
        } else if text == "/COLOR" {
            if let Some(last_color) = colors.pop() {
                let ends_with_colon = matches!(
                    result.last(),
                    Some(DescriptionToken::Plain { text, .. })
                        if text.ends_with(':') || text.ends_with('：')
                );
                if ends_with_colon && last_color.is_bold && colors.is_empty() {
                    for tok in &mut result[last_color.start_token_idx..] {
                        match tok {
                            DescriptionToken::Plain { style, .. } => {
                                if *style != TokenStyle::Light {
                                    *style = TokenStyle::Dimmed;
                                }
                            }
                            DescriptionToken::Reference { override_style, .. }
                            | DescriptionToken::Icon { override_style, .. }
                                if *override_style != Some(TokenStyle::Light) => {
                                    *override_style = Some(TokenStyle::Dimmed);
                                }
                            _ => {}
                        }
                    }
                }
            }
        } else if let Some(r) = text.strip_prefix("REF#") {
            let mut using_keyword_id: Option<i64> = None;
            let mut selector: Option<String> = None;

            if r == "D__KEY__ELEMENT" {
                let damage_type = key_map
                    .get(r)
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                if let Some(kw_id) = damage_keyword_id(damage_type) {
                    using_keyword_id = Some(kw_id);
                } else {
                    result.push(DescriptionToken::Errored {
                        text: r.to_string(),
                    });
                    continue;
                }
            } else if let Some(val) = key_map.get(r).filter(|v| is_json_truthy(v)) {
                result.push(DescriptionToken::Plain {
                    text: json_value_to_string(val),
                    style: current_style,
                    color: None,
                });
                continue;
            } else {
                let mut chars = r.chars();
                let ref_type = chars.next().map(|c| c.to_string()).unwrap_or_default();
                let rest = chars.as_str();
                let selectors: Vec<&str> = rest.split('|').collect();
                selector = selectors
                    .get(1)
                    .copied()
                    .filter(|s| *s != "nc")
                    .map(|s| s.to_string());
                let id = selectors
                    .first()
                    .and_then(|s| s.parse::<i64>().ok())
                    .unwrap_or(0);

                if ref_type == "K" {
                    if let Some(mapped) = ctx.keyword_to_entity_map.get(&id) {
                        result.push(DescriptionToken::Reference {
                            ref_type: if mapped.is_skill() {
                                "S".to_string()
                            } else {
                                "C".to_string()
                            },
                            id: mapped.id(),
                            override_style,
                            manual_color: None,
                        });
                    } else {
                        using_keyword_id = Some(id);
                    }
                } else if ctx.names.contains_key(&id) {
                    let manual_color = ctx
                        .character_to_element_keyword_id_map
                        .get(&id)
                        .and_then(|kw| keyword_color(*kw))
                        .map(|s| s.to_string());
                    result.push(DescriptionToken::Reference {
                        ref_type,
                        id,
                        override_style,
                        manual_color,
                    });
                } else {
                    result.push(DescriptionToken::Errored {
                        text: format!("{ref_type}{id}"),
                    });
                }
            }

            if let Some(kw_id) = using_keyword_id {
                let negative_id = -kw_id;
                if let Some(keyword) = ctx.keywords.iter().find(|k| k.id == negative_id) {
                    let raw_name_parts: Vec<&str> = keyword.raw_name.split('|').collect();
                    let mut raw_name = raw_name_parts.first().copied().unwrap_or("");
                    if let Some(sel) = selector.as_deref()
                        && let Some(found) = raw_name_parts.iter().find(|s| s.starts_with(sel))
                            && let Some((_, rhs)) = found.split_once(':') {
                                raw_name = rhs;
                            }
                    result.push(DescriptionToken::HiddenKeyword { id: kw_id });
                    let empty_km = HashMap::new();
                    let inner_tokens = parse_description(ctx, raw_name, &empty_km, false);
                    for tok in inner_tokens {
                        match tok {
                            DescriptionToken::Plain {
                                text,
                                style: inner_style,
                                color: inner_color,
                            } => {
                                let final_style = if current_style == TokenStyle::Normal {
                                    inner_style
                                } else {
                                    current_style
                                };
                                let final_color = keyword_color(kw_id)
                                    .map(|s| s.to_string())
                                    .or(inner_color);
                                result.push(DescriptionToken::Plain {
                                    text,
                                    style: final_style,
                                    color: final_color,
                                });
                            }
                            DescriptionToken::Reference {
                                ref_type,
                                id,
                                override_style: inner_ovr,
                                manual_color,
                            } => {
                                result.push(DescriptionToken::Reference {
                                    ref_type,
                                    id,
                                    override_style: override_style.or(inner_ovr),
                                    manual_color,
                                });
                            }
                            DescriptionToken::Icon {
                                id,
                                override_style: inner_ovr,
                            } => {
                                result.push(DescriptionToken::Icon {
                                    id,
                                    override_style: override_style.or(inner_ovr),
                                });
                            }
                            other => result.push(other),
                        }
                    }
                } else {
                    result.push(DescriptionToken::Errored {
                        text: format!("K{kw_id}"),
                    });
                }
            }
        } else if let Some(rest) = text.strip_prefix("BOXED#") {
            let parts: Vec<&str> = rest.split('#').collect();
            let kw_id = parts.first().and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
            let count = parts.get(1).copied().unwrap_or("");
            let kw_name = ctx
                .keywords
                .iter()
                .find(|k| k.id == -kw_id)
                .map(|k| k.name.as_str())
                .unwrap_or("");
            result.push(DescriptionToken::BoxedKeyword {
                text: format!("{kw_name}：{count}"),
            });
        } else if let Some(rest) = text.strip_prefix("SPRITE#") {
            let id = rest.parse::<i64>().unwrap_or(0);
            result.push(DescriptionToken::Icon { id, override_style });
        } else if !text.is_empty() {
            result.push(DescriptionToken::Plain {
                text: text.to_string(),
                style: current_style,
                color: color_opt,
            });
        }
    }

    result
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppendScope {
    All,
    SelfOnly,
    ChildrenOnly,
}

#[derive(Clone, Copy)]
enum ChildLike<'a> {
    Skill(&'a SkillRawData),
    Entity(&'a EntityRawData),
}

impl<'a> ChildLike<'a> {
    fn id(self) -> i64 {
        match self {
            ChildLike::Skill(s) => s.id,
            ChildLike::Entity(e) => e.id,
        }
    }

    fn raw_description_of(self) -> &'a str {
        match self {
            ChildLike::Skill(s) => &s.raw_description,
            ChildLike::Entity(e) => {
                if !e.raw_description.is_empty() {
                    &e.raw_description
                } else if let Some(d) = e.raw_dynamic_description.as_deref().filter(|s| !s.is_empty()) {
                    d
                } else if let Some(p) = e.raw_playing_description.as_deref().filter(|s| !s.is_empty()) {
                    p
                } else {
                    ""
                }
            }
        }
    }

    fn key_map(self) -> Option<&'a HashMap<String, serde_json::Value>> {
        match self {
            ChildLike::Skill(s) => s.key_map.as_ref(),
            ChildLike::Entity(_) => None,
        }
    }
}

fn append_children_inner(
    ctx: &mut RenderContext<'_>,
    item: ChildLike<'_>,
    scope: AppendScope,
) -> Vec<ParsedChild> {
    let empty_km = HashMap::new();
    let km = item.key_map().unwrap_or(&empty_km);
    let parsed_description = parse_description(ctx, item.raw_description_of(), km, false);
    let mut result = Vec::new();

    if scope != AppendScope::ChildrenOnly {
        match item {
            ChildLike::Skill(s) => {
                let mut raw = s.clone();
                if let Some(bi) = ctx.skill_buff_icons.get(&raw.id) {
                    raw.icon = Some(bi.clone());
                }
                result.push(ParsedChild::Skill(ParsedSkill {
                    raw,
                    parsed_description: parsed_description.clone(),
                    children: Vec::new(),
                }));
            }
            ChildLike::Entity(e) => {
                let mut raw = e.clone();
                if raw.tags.iter().any(|t| t == "GCG_TAG_VEHICLE") && !raw.skills.is_empty() {
                    let mut move_buff_icon = false;
                    if let Some(bi) = raw.buff_icon.clone() {
                        for sk in &raw.skills {
                            if sk.skill_type == "GCG_SKILL_TAG_VEHICLE" {
                                ctx.skill_buff_icons.insert(sk.id, bi.clone());
                                move_buff_icon = true;
                            }
                        }
                        for sk in &mut ctx.skills {
                            if raw.skills.iter().any(|rs| rs.id == sk.id)
                                && sk.skill_type == "GCG_SKILL_TAG_VEHICLE"
                            {
                                sk.icon = Some(bi.clone());
                            }
                        }
                    }
                    if move_buff_icon {
                        raw.buff_icon = None;
                    }
                }
                result.push(ParsedChild::Entity(ParsedEntity {
                    raw,
                    parsed_description: parsed_description.clone(),
                }));
            }
        }
    }

    if scope == AppendScope::SelfOnly {
        return result;
    }

    let manual_children = children_config(item.id());
    let sub_scope = if manual_children.is_some() {
        AppendScope::SelfOnly
    } else {
        AppendScope::All
    };
    let children_tokens = if let Some(manual) = manual_children {
        parse_description(ctx, manual, &empty_km, false)
    } else {
        parsed_description
    };

    for tok in children_tokens {
        match tok {
            DescriptionToken::Reference { ref_type, id, .. } => {
                if ctx.sup_ids.contains(&id) {
                    continue;
                }
                ctx.sup_ids.push(id);
                match ref_type.as_str() {
                    "S" => {
                        if let Some(sk) = ctx.skills.iter().find(|s| s.id == id).cloned() {
                            result.extend(append_children_inner(ctx, ChildLike::Skill(&sk), sub_scope));
                        }
                    }
                    "C" => {
                        if let Some(ent) = ctx.generic_entities.iter().find(|e| e.id == id) {
                            result.extend(append_children_inner(ctx, ChildLike::Entity(ent), sub_scope));
                        }
                    }
                    _ => {}
                }
            }
            DescriptionToken::HiddenKeyword { id } if is_shown_keyword(id) => {
                if ctx.sup_ids.contains(&(-id)) {
                    continue;
                }
                ctx.sup_ids.push(-id);
                if let Some(kw) = ctx.keywords.iter().find(|k| k.id == -id) {
                    let kw_desc = parse_description(ctx, &kw.raw_description, &empty_km, false);
                    result.push(ParsedChild::Keyword(ParsedKeyword {
                        raw: kw.clone(),
                        parsed_description: kw_desc,
                    }));
                }
            }
            _ => {}
        }
    }

    result
}

pub fn parse_character_skill(ctx: &mut RenderContext<'_>, skill: &SkillRawData) -> ParsedSkill {
    let empty_km = HashMap::new();
    let km = skill.key_map.as_ref().unwrap_or(&empty_km);
    let parsed_description = parse_description(ctx, &skill.raw_description, km, true);
    let children = append_children_inner(ctx, ChildLike::Skill(skill), AppendScope::ChildrenOnly);
    ParsedSkill {
        raw: skill.clone(),
        parsed_description,
        children,
    }
}

pub fn parse_character(ctx: &mut RenderContext<'_>, data: &CharacterRawData) -> ParsedCharacter {
    for sk in &data.skills {
        if !sk.hidden {
            ctx.sup_ids.push(sk.id);
        }
    }
    let parsed_skills: Vec<ParsedSkill> = data
        .skills
        .iter()
        .filter(|sk| !sk.hidden)
        .map(|sk| parse_character_skill(ctx, sk))
        .collect();

    let mut debug_children = Vec::new();
    for sk in &data.skills {
        if sk.hidden && !ctx.sup_ids.contains(&sk.id) {
            debug_children.extend(append_children_inner(
                ctx,
                ChildLike::Skill(sk),
                AppendScope::SelfOnly,
            ));
        }
    }
    for &rel_id in related_entities(data.id) {
        if let Some(ent) = ctx.generic_entities.iter().find(|e| e.id == rel_id) {
            debug_children.extend(append_children_inner(
                ctx,
                ChildLike::Entity(ent),
                AppendScope::SelfOnly,
            ));
        }
    }

    ParsedCharacter {
        raw: data.clone(),
        parsed_skills,
        debug_children,
    }
}

pub fn parse_action_card(ctx: &mut RenderContext<'_>, data: &EntityRawData) -> ParsedActionCard {
    ctx.sup_ids.push(data.id);
    let mut description = ChildLike::Entity(data).raw_description_of().to_string();
    if data.tags.iter().any(|t| t == "GCG_TAG_ADVENTURE_PLACE") {
        description.push_str("\\n");
        description.push_str(adventure_place_additional_desc(ctx.language));
    }
    let children = append_children_inner(ctx, ChildLike::Entity(data), AppendScope::ChildrenOnly);

    let mut debug_children = Vec::new();
    for &rel_id in related_entities(data.id) {
        if let Some(ent) = ctx.generic_entities.iter().find(|e| e.id == rel_id) {
            debug_children.extend(append_children_inner(
                ctx,
                ChildLike::Entity(ent),
                AppendScope::SelfOnly,
            ));
        }
    }

    let empty_km = HashMap::new();
    let parsed_description = parse_description(ctx, &description, &empty_km, false);

    ParsedActionCard {
        raw: data.clone(),
        parsed_description,
        children,
        debug_children,
    }
}

pub fn is_action_card(entity_type: &str) -> bool {
    matches!(
        entity_type,
        "GCG_CARD_EVENT" | "GCG_CARD_MODIFY" | "GCG_CARD_ASSIST"
    )
}

pub fn get_versioned_action_cards<'a>(
    entities: &'a [EntityRawData],
    version: &str,
    include_talent: bool,
) -> Vec<&'a EntityRawData> {
    entities
        .iter()
        .filter(|entry| {
            entry.since_version.as_deref() == Some(version)
                && (entry.share_id.is_some()
                    || entry.tags.iter().any(|t| t == "GCG_TAG_ADVENTURE_PLACE"))
                && (include_talent || !entry.tags.iter().any(|t| t == "GCG_TAG_TALENT"))
        })
        .collect()
}

pub fn has_display_cost(entity_type: &str, play_cost: Option<&[PlayCost]>) -> bool {
    play_cost.is_some()
        && (is_action_card(entity_type) || entity_type.starts_with("GCG_SKILL_TAG_"))
}

pub fn collect_visible_code_ids(
    character: Option<&ParsedCharacter>,
    action_cards: &[ParsedActionCard],
) -> Vec<i64> {
    fn collect_child_ids(child: &ParsedChild, ids: &mut Vec<i64>) {
        ids.push(child.id());
        if let ParsedChild::Skill(sk) = child {
            for nested in &sk.children {
                collect_child_ids(nested, ids);
            }
        }
    }

    let mut ids = Vec::new();
    if let Some(ch) = character {
        ids.push(ch.raw.id);
        for sk in &ch.parsed_skills {
            ids.push(sk.raw.id);
            for child in &sk.children {
                collect_child_ids(child, &mut ids);
            }
        }
        for child in &ch.debug_children {
            collect_child_ids(child, &mut ids);
        }
    }
    for card in action_cards {
        ids.push(card.raw.id);
        for child in &card.children {
            collect_child_ids(child, &mut ids);
        }
        for child in &card.debug_children {
            collect_child_ids(child, &mut ids);
        }
    }
    ids
}

pub fn collect_dependency_code_entries<'a>(
    visible_ids: &[i64],
    results: Option<&'a [CodeAnalyzerResult]>,
) -> Vec<&'a CodeAnalyzerResult> {
    let Some(results) = results else {
        return Vec::new();
    };
    let by_id: HashMap<i64, &'a CodeAnalyzerResult> = results.iter().map(|r| (r.id, r)).collect();
    let visible_set: HashSet<i64> = visible_ids.iter().copied().collect();
    let mut visited = HashSet::new();
    let mut deps = Vec::new();

    fn visit<'a>(
        id: i64,
        by_id: &HashMap<i64, &'a CodeAnalyzerResult>,
        visible_set: &HashSet<i64>,
        visited: &mut HashSet<i64>,
        deps: &mut Vec<&'a CodeAnalyzerResult>,
    ) {
        if !visited.insert(id) {
            return;
        }
        let Some(entry) = by_id.get(&id).copied() else {
            return;
        };
        if !visible_set.contains(&id) && !entry.code.trim().is_empty() {
            deps.push(entry);
        }
        for &dep in &entry.dependencies {
            visit(dep, by_id, visible_set, visited, deps);
        }
    }

    for &id in visible_ids {
        if let Some(entry) = by_id.get(&id) {
            for &dep in &entry.dependencies {
                visit(dep, &by_id, &visible_set, &mut visited, &mut deps);
            }
        }
    }
    deps
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_data() -> AllRawData {
        AllRawData {
            keywords: vec![
                KeywordRawData {
                    id: -3,
                    raw_name: "可用次数".to_string(),
                    name: "可用次数".to_string(),
                    raw_description: "".to_string(),
                    description: "".to_string(),
                },
                KeywordRawData {
                    id: -104,
                    raw_name: "{SPRITE_PRESET#2104}雷元素伤害".to_string(),
                    name: "雷元素伤害".to_string(),
                    raw_description: "".to_string(),
                    description: "".to_string(),
                },
                KeywordRawData {
                    id: -52,
                    raw_name: "下落攻击".to_string(),
                    name: "下落攻击".to_string(),
                    raw_description: "".to_string(),
                    description: "".to_string(),
                },
            ],
            characters: vec![CharacterRawData {
                id: 1415,
                name: "瓦雷莎".to_string(),
                tags: vec!["GCG_TAG_ELEMENT_ELECTRO".to_string()],
                ..Default::default()
            }],
            entities: vec![EntityRawData {
                id: 114151,
                name: "夜魂加持".to_string(),
                ..Default::default()
            }],
        }
    }

    #[test]
    fn test_parse_description_dimmed_colon_and_boxed_and_parens() {
        let data = sample_data();
        let ctx = create_render_context(&data, Language::CHS);
        let mut km = HashMap::new();
        km.insert("D__KEY__DAMAGE".to_string(), json!(1));
        km.insert("D__KEY__ELEMENT".to_string(), json!("GCG_ELEMENT_ELECTRO"));

        let tokens = parse_description(
            &ctx,
            "【被动】<color=#FFFFFFFF><color=#FFFFFFFF>$[A1415]</color>使用技能后：</color>造成$[D__KEY__DAMAGE]点$[D__KEY__ELEMENT]。\\n<color=#FFFFFFFF>$[K3]: 2</color>\\n(仅限测试)",
            &km,
            false,
        );

        assert!(matches!(
            &tokens[0],
            DescriptionToken::Plain {
                text,
                style: TokenStyle::Normal,
                ..
            } if text == "【被动】"
        ));
        assert!(matches!(
            &tokens[1],
            DescriptionToken::Reference {
                ref_type,
                id: 1415,
                override_style: Some(TokenStyle::Dimmed),
                ..
            } if ref_type == "A"
        ));
        assert!(matches!(
            &tokens[2],
            DescriptionToken::Plain {
                text,
                style: TokenStyle::Dimmed,
                ..
            } if text == "使用技能后："
        ));
        assert!(tokens.iter().any(|t| matches!(
            t,
            DescriptionToken::BoxedKeyword { text } if text == "可用次数：2"
        )));
        assert!(tokens.iter().any(|t| matches!(
            t,
            DescriptionToken::Plain { text, style: TokenStyle::Light, .. } if text == "（仅限测试）"
        )));
        assert!(tokens.iter().any(|t| matches!(
            t,
            DescriptionToken::Icon { id: 2104, .. }
        )));
    }
}
