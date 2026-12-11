use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum Language {
    #[default]
    CHS,
    EN,
}

impl Language {
    pub fn as_str(self) -> &'static str {
        match self {
            Language::CHS => "CHS",
            Language::EN => "EN",
        }
    }

    pub fn is_cjk(self) -> bool {
        matches!(self, Language::CHS)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum RenderFormat {
    #[default]
    Png,
    Jpeg,
    Webp,
}

impl RenderFormat {
    pub fn mime_type(self) -> &'static str {
        match self {
            RenderFormat::Png => "image/png",
            RenderFormat::Jpeg => "image/jpeg",
            RenderFormat::Webp => "image/webp",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RenderMode {
    Character,
    SingleActionCard,
    VersionedActionCards,
    BalanceAdjustment,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayCost {
    #[serde(rename = "type")]
    pub cost_type: String,
    pub count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SkillRawData {
    pub id: i64,
    #[serde(rename = "type")]
    pub skill_type: String,
    pub name: String,
    pub english_name: String,
    pub raw_description: String,
    pub description: String,
    pub play_cost: Vec<PlayCost>,
    pub hidden: bool,
    pub key_map: Option<HashMap<String, serde_json::Value>>,
    pub icon_hash: Option<String>,
    pub icon: Option<String>,
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CharacterRawData {
    pub sub_elements: Vec<String>,
    pub id: i64,
    pub share_id: Option<i64>,
    pub since_version: Option<String>,
    pub name: String,
    pub english_name: String,
    pub tags: Vec<String>,
    pub story_title: Option<String>,
    pub story_text: Option<String>,
    pub skills: Vec<SkillRawData>,
    pub hp: i32,
    pub max_energy: i32,
    pub card_face: String,
    pub icon: String,
    pub card_face_url: Option<String>,
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct EntityRawData {
    pub shown_token_name: Option<String>,
    pub share_id: Option<i64>,
    pub since_version: Option<String>,
    pub related_character_id: Option<i64>,
    pub related_character_tags: Vec<String>,
    pub story_title: Option<String>,
    pub story_text: Option<String>,
    pub raw_dynamic_description: Option<String>,
    pub dynamic_description: Option<String>,
    pub play_cost: Vec<PlayCost>,
    pub id: i64,
    #[serde(rename = "type")]
    pub entity_type: String,
    pub name: String,
    pub english_name: String,
    pub tags: Vec<String>,
    pub skills: Vec<SkillRawData>,
    pub raw_description: String,
    pub description: String,
    pub raw_playing_description: Option<String>,
    pub playing_description: Option<String>,
    pub hidden: bool,
    pub remain_after_die: bool,
    pub persist_effect_type: Option<String>,
    pub buff_type: Option<String>,
    pub hint_type: Option<String>,
    pub shown_token: Option<String>,
    pub shown_icon: Option<String>,
    pub card_face: Option<String>,
    pub buff_icon: Option<String>,
    pub buff_icon_hash: Option<String>,
    pub card_face_url: Option<String>,
    pub buff_icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct KeywordRawData {
    pub id: i64,
    pub raw_name: String,
    pub name: String,
    pub raw_description: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AllRawData {
    pub keywords: Vec<KeywordRawData>,
    pub characters: Vec<CharacterRawData>,
    pub entities: Vec<EntityRawData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StaticDataMetadata {
    pub latest_version: String,
    pub available_versions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct CodeAnalyzerResult {
    pub id: i64,
    pub dependencies: Vec<i64>,
    pub code: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenStyle {
    Normal,
    Strong,
    Light,
    Dimmed,
}

#[derive(Debug, Clone)]
pub enum DescriptionToken {
    Plain {
        text: String,
        style: TokenStyle,
        color: Option<String>,
    },
    BoxedKeyword {
        text: String,
    },
    HiddenKeyword {
        id: i64,
    },
    Reference {
        ref_type: String,
        id: i64,
        override_style: Option<TokenStyle>,
        manual_color: Option<String>,
    },
    Errored {
        text: String,
    },
    LineBreak,
    Icon {
        id: i64,
        override_style: Option<TokenStyle>,
    },
}

pub type ParsedDescription = Vec<DescriptionToken>;

#[derive(Debug, Clone)]
pub struct ParsedSkill {
    pub raw: SkillRawData,
    pub parsed_description: ParsedDescription,
    pub children: Vec<ParsedChild>,
}

#[derive(Debug, Clone)]
pub struct ParsedEntity {
    pub raw: EntityRawData,
    pub parsed_description: ParsedDescription,
}

#[derive(Debug, Clone)]
pub struct ParsedActionCard {
    pub raw: EntityRawData,
    pub parsed_description: ParsedDescription,
    pub children: Vec<ParsedChild>,
    pub debug_children: Vec<ParsedChild>,
}

#[derive(Debug, Clone)]
pub struct ParsedKeyword {
    pub raw: KeywordRawData,
    pub parsed_description: ParsedDescription,
}

#[derive(Debug, Clone)]
pub enum ParsedChild {
    Skill(ParsedSkill),
    Entity(ParsedEntity),
    Keyword(ParsedKeyword),
}

impl ParsedChild {
    pub fn id(&self) -> i64 {
        match self {
            ParsedChild::Skill(s) => s.raw.id,
            ParsedChild::Entity(e) => e.raw.id,
            ParsedChild::Keyword(k) => k.raw.id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            ParsedChild::Skill(s) => &s.raw.name,
            ParsedChild::Entity(e) => &e.raw.name,
            ParsedChild::Keyword(k) => &k.raw.name,
        }
    }

    pub fn entity_type(&self) -> &str {
        match self {
            ParsedChild::Skill(s) => &s.raw.skill_type,
            ParsedChild::Entity(e) => &e.raw.entity_type,
            ParsedChild::Keyword(_) => "GCG_RULE_EXPLANATION",
        }
    }

    pub fn tags(&self) -> &[String] {
        match self {
            ParsedChild::Entity(e) => &e.raw.tags,
            _ => &[],
        }
    }

    pub fn hidden(&self) -> bool {
        match self {
            ParsedChild::Skill(s) => s.raw.hidden,
            ParsedChild::Entity(e) => e.raw.hidden,
            ParsedChild::Keyword(_) => false,
        }
    }

    pub fn remain_after_die(&self) -> bool {
        match self {
            ParsedChild::Entity(e) => e.raw.remain_after_die,
            _ => false,
        }
    }

    pub fn shown_icon(&self) -> Option<&str> {
        match self {
            ParsedChild::Entity(e) => e.raw.shown_icon.as_deref(),
            _ => None,
        }
    }

    pub fn card_face(&self) -> Option<&str> {
        match self {
            ParsedChild::Entity(e) => e.raw.card_face.as_deref().filter(|s| !s.is_empty()),
            _ => None,
        }
    }

    pub fn card_face_url(&self) -> Option<&str> {
        match self {
            ParsedChild::Entity(e) => e.raw.card_face_url.as_deref().filter(|s| !s.is_empty()),
            _ => None,
        }
    }

    pub fn play_cost(&self) -> Option<&[PlayCost]> {
        match self {
            ParsedChild::Skill(s) => Some(&s.raw.play_cost),
            ParsedChild::Entity(e) => Some(&e.raw.play_cost),
            ParsedChild::Keyword(_) => None,
        }
    }

    pub fn parsed_description(&self) -> &ParsedDescription {
        match self {
            ParsedChild::Skill(s) => &s.parsed_description,
            ParsedChild::Entity(e) => &e.parsed_description,
            ParsedChild::Keyword(k) => &k.parsed_description,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ParsedCharacter {
    pub raw: CharacterRawData,
    pub parsed_skills: Vec<ParsedSkill>,
    pub debug_children: Vec<ParsedChild>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StringOrInt {
    Int(i64),
    Str(String),
}

impl StringOrInt {
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            StringOrInt::Int(n) => Some(*n),
            StringOrInt::Str(s) => s.trim().parse::<i64>().ok(),
        }
    }

    pub fn as_string(&self) -> String {
        match self {
            StringOrInt::Int(n) => n.to_string(),
            StringOrInt::Str(s) => s.clone(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdjustmentRecord {
    pub id: StringOrInt,
    pub subject: String,
    #[serde(rename = "type")]
    pub adj_type: String,
    pub old_data: String,
    pub new_data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdjustmentData {
    pub id: StringOrInt,
    #[serde(default)]
    pub offset: f32,
    pub adjustment: Vec<AdjustmentRecord>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderRequest {
    pub id: Option<i64>,
    pub mode: Option<RenderMode>,
    pub language: Option<Language>,
    pub cardback_image: Option<String>,
    pub version: Option<String>,
    pub author_name: Option<String>,
    pub author_image_url: Option<String>,
    pub display_id: Option<bool>,
    pub display_story: Option<bool>,
    pub mirrored_layout: Option<bool>,
    pub debug: Option<bool>,
    pub render_format: Option<RenderFormat>,
    pub render_quality: Option<f32>,
    pub watermark_text: Option<String>,
    pub include_talent: Option<bool>,
    pub versioned_action_card_selection: Option<Vec<bool>>,
    pub adjustments: Option<Vec<AdjustmentData>>,
}

#[derive(Debug, Clone)]
pub struct RenderOptions {
    pub mode: RenderMode,
    pub character_id: i64,
    pub action_card_id: i64,
    pub language: Language,
    pub version: String,
    pub cardback_image: String,
    pub author_name: Option<String>,
    pub author_image_url: Option<String>,
    pub display_id: bool,
    pub display_story: bool,
    pub mirrored_layout: bool,
    pub debug: bool,
    pub format: RenderFormat,
    pub quality: f32,
    pub watermark_text: Option<String>,
    pub include_talent: bool,
    pub versioned_action_card_selection: Option<Vec<bool>>,
    pub adjustments: Vec<AdjustmentData>,
}

impl RenderRequest {
    pub fn into_options(self) -> Result<RenderOptions, &'static str> {
        let id = self.id.unwrap_or(0);
        let mode = match self.mode {
            Some(m) => m,
            None => {
                if self.id.is_none() {
                    return Err("Missing required field: id");
                }
                if id > 100000 {
                    RenderMode::SingleActionCard
                } else {
                    RenderMode::Character
                }
            }
        };
        Ok(RenderOptions {
            mode,
            character_id: id,
            action_card_id: id,
            language: self.language.unwrap_or(Language::CHS),
            version: self.version.unwrap_or_else(|| "latest".to_string()),
            cardback_image: self
                .cardback_image
                .unwrap_or_else(|| "UI_Gcg_CardBack_Championship_11".to_string()),
            author_name: self.author_name,
            author_image_url: self.author_image_url,
            display_id: self.display_id.unwrap_or(true),
            display_story: self.display_story.unwrap_or(true),
            mirrored_layout: self.mirrored_layout.unwrap_or(false),
            debug: self.debug.unwrap_or(false),
            format: self.render_format.unwrap_or(RenderFormat::Png),
            quality: self.render_quality.unwrap_or(1.0),
            watermark_text: self.watermark_text,
            include_talent: self.include_talent.unwrap_or(false),
            versioned_action_card_selection: self.versioned_action_card_selection,
            adjustments: self.adjustments.unwrap_or_default(),
        })
    }
}

#[derive(Debug, Clone)]
pub enum ImageSource {
    LocalAsset(String),
    RemoteRaw(String),
    RemoteUrl(String),
    Placeholder {
        w: u32,
        h: u32,
        #[allow(dead_code)]
        label: String,
    },
}
