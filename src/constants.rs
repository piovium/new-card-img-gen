use crate::model::{ImageSource, Language};

pub const BOLD_COLOR: &str = "#FFFFFFFF";

pub const CARD_NORMAL_FRAME: &str = "assets/frame/card_frame_normal.png";
pub const CARD_LEGEND_FRAME: &str = "assets/frame/card_frame_legend.png";
pub const KEYWORD_CARD_FRAME: &str = "assets/frame/keyword_card_frame.png";
pub const KEYWORD_CARDBACK_REPEAT: &str = "assets/frame/card_back_repeat.png";
pub const KEYWORD_CARDBACK_BOTTOM: &str = "assets/frame/card_back_bottom.png";
pub const PAGE_TITLE_ICON: &str = "assets/frame/pagetitle.png";
pub const HEADER_DECOR: &str = "assets/frame/header_decor.png";
pub const HEADER_DECOR_ONECARD: &str = "assets/frame/header_decor_onecard.png";
pub const TITLE_ICON: &str = "assets/frame/TitleIcon.png";
pub const FIGURE_DECOR: &str = "assets/frame/figure.png";
pub const READONLY_MARK: &str = "assets/frame/read.png";
pub const NEW_SIGN_CHS: &str = "assets/frame/new_CHS.png";
pub const NEW_SIGN_EN: &str = "assets/frame/new_EN.png";
pub const OLD_SIGN_CHS: &str = "assets/frame/old_CHS.png";
pub const OLD_SIGN_EN: &str = "assets/frame/old_EN.png";
pub const DEFAULT_LOGO: &str = "vite.svg";

pub const AVATAR_CARD_HP: &str = "assets/UI_TeyvatCard_LifeBg.png";
pub const AVATAR_CARD_ENERGY: &str = "assets/UI_TeyvatCard_LifeBg3.png";

pub fn special_energy(character_id: i64) -> Option<(&'static str, usize)> {
    match character_id {
        1315 => Some(("assets/UI_TeyvatCard_LifeBg_Mavuika1.png", 3)),
        1116 => Some(("assets/UI_TeyvatCard_LifeBg_SKK01.png", 1)),
        _ => None,
    }
}

pub fn children_config(id: i64) -> Option<&'static str> {
    match id {
        11154 => Some("$[C111159],$[C111152],$[C111153],$[C111154],$[C111155]"),
        12082 => Some("$[C112081],$[C112082]"),
        12111 => Some("_"),
        12132 => Some("$[C112131],$[C112132],$[C112133],$[C122]"),
        12134 => Some("$[C112101]"),
        12142 => Some("$[C112142],$[S1121422],$[C112143],$[C112141]"),
        12171 => Some("_"),
        12173 => Some("$[C112171]"),
        12174 => Some("$[K3001],$[K3009],$[K3010],$[C112174],$[C204],$[C205],$[C202],$[C211],$[C212]"),
        13141 => Some("_"),
        13152 => Some(
            "$[C113151],$[C113154],$[S1131541],$[C113155],$[S1131551],$[C113156],$[S1131561],$[S13155]",
        ),
        14091 => Some("_"),
        14092 => Some("$[C114091]"),
        14121 => Some("_"),
        14151 => Some("_"),
        14174 => Some("$[K3001],$[C205],$[C204],$[C207]"),
        14182 => Some("$[C114181],$[S14185]"),
        14184 => Some("$[K3001],$[C205],$[C204]"),
        15114 => Some("$[C115113],$[C115114],$[C115115],$[C115116],$[C115117]"),
        15133 => Some("$[C115133],$[C115134],$[C115135],$[C115136]"),
        15153 => Some("$[C115153],$[C115154],$[C115155],$[C115156]"),
        15162 => Some("$[C170]"),
        15164 => Some("$[C115161],$[C115162],$[C115163],$[C115164],$[C115165],$[C202]"),
        15172 => Some("$[C115171],$[C115172],$[S15174],$[S15175]"),
        15173 => Some("$[C115179]"),
        16063 => Some("$[C116062]"),
        16092 => Some("$[C116091],$[C116092],$[C116093],$[C116095],$[C116096]"),
        216091 => Some("$[C116094]"),
        16111 => Some("_"),
        16113 => Some("_"),
        16144 => Some("$[K3010],$[C211],$[C212],$[C218]"),
        17082 => Some("$[C117082]"),
        21022 => Some("$[C121022]"),
        21023 => Some("_"),
        21024 => Some("$[C121021],$[K1013],$[S63011],$[S63012],$[S63013],$[C163011]"),
        221031 => Some("$[C121022]"),
        21052 => Some(
            "$[C121051],$[C121054],$[C121055],$[C121056],$[C121057],$[C121058],$[C121059],$[C203],$[C121052],$[C172],$[C202]",
        ),
        22012 => Some("$[C122011],$[C122012],$[C122013]"),
        22013 => Some("_"),
        22052 => Some("_"),
        22053 => Some("$[C122051],$[S1220511],$[S1220512]$[C122052]"),
        23032 => Some("$[C123032]"),
        23053 => Some("_"),
        27032 => Some("$[C127033]"),
        322027 => Some(
            "$[C302206],$[C302207],$[C302208],$[C302209],$[C302210],$[C302211],$[C302212],$[C302213],$[C302214],$[C302215]",
        ),
        322033 => Some(
            "$[K1050],$[C302229],$[C302230],$[C302231],$[C302220],$[C302221],$[C302222],$[C302223],$[C302224],$[C302225],$[C302226],$[C302227],$[C302228]",
        ),
        330012 => Some("$[C300008],$[C300009]"),
        331702 => Some("_"),
        332016 => Some("$[C303216],$[C303217],$[C303218],$[C303219]"),
        332032 => Some("$[C332033],$[C332034],$[C332035]"),
        333020 => Some("$[C333021],$[C333022],$[C333023],$[C333024],$[C333025],$[C333026]"),
        333027 => Some("_"),
        321042 => Some("$[C301043],$[C301044],$[C301045]"),
        331014 => Some("$[K67],$[C303141],$[C303142],$[C201],$[C207]"),
        _ => None,
    }
}

pub fn is_shown_keyword(id: i64) -> bool {
    matches!(id, 1012 | 1013 | 1050 | 66 | 67 | 3001 | 3009 | 3010)
}

pub fn is_cost_readonly_entity(id: i64) -> bool {
    matches!(
        id,
        111159
            | 112131
            | 112132
            | 112133
            | 112142
            | 13164
            | 115112
            | 115142
            | 115152
            | 116102
            | 116112
            | 300008
            | 300009
            | 302220
            | 302221
            | 302222
            | 302223
            | 302224
            | 302225
            | 302226
            | 302227
            | 302228
            | 302229
            | 302230
            | 302231
            | 333021
            | 333022
            | 333023
            | 333024
            | 333025
            | 333026
            | 17126
            | 121054
            | 121055
            | 121056
            | 121057
            | 121058
            | 121059
    )
}

pub fn cost_type_img_name(cost_type: &str) -> Option<&'static str> {
    match cost_type {
        "GCG_COST_DICE_VOID" => Some("Diff"),
        "GCG_COST_DICE_CRYO" => Some("Ice"),
        "GCG_COST_DICE_HYDRO" => Some("Water"),
        "GCG_COST_DICE_PYRO" => Some("Fire"),
        "GCG_COST_DICE_ELECTRO" => Some("Electric"),
        "GCG_COST_DICE_ANEMO" => Some("Wind"),
        "GCG_COST_DICE_GEO" => Some("Rock"),
        "GCG_COST_DICE_DENDRO" => Some("Grass"),
        "GCG_COST_DICE_SAME" => Some("Same"),
        "GCG_COST_ENERGY" => Some("Energy"),
        "GCG_COST_LEGEND" => Some("Legend"),
        "GCG_COST_SPECIAL_ENERGY" => Some("Energy_Mavuika"),
        "GCG_COST_SKIRK_SPECIAL_ENERGY" => Some("Energy_SKK"),
        _ => None,
    }
}

pub fn dice_image_path(cost_type: &str) -> Option<String> {
    cost_type_img_name(cost_type).map(|name| format!("assets/UI_Gcg_DiceL_{name}_Glow_HD.png"))
}

pub fn type_tag_text(lang: Language, tag: &str) -> Option<&'static str> {
    match lang {
        Language::CHS => match tag {
            "GCG_RULE_EXPLANATION" => Some("规则解释"),
            "GCG_SKILL_TAG_A" => Some("普通攻击"),
            "GCG_SKILL_TAG_E" => Some("元素战技"),
            "GCG_SKILL_TAG_Q" => Some("元素爆发"),
            "GCG_SKILL_TAG_PASSIVE" => Some("被动技能"),
            "GCG_SKILL_TAG_VEHICLE" => Some("特技"),
            "GCG_CARD_EVENT" => Some("事件牌"),
            "GCG_CARD_ONSTAGE" => Some("出战状态"),
            "GCG_CARD_STATE" => Some("状态"),
            "GCG_CARD_SUMMON" => Some("召唤物"),
            "GCG_CARD_ASSIST" => Some("支援牌"),
            "GCG_CARD_MODIFY" => Some("装备牌"),
            "GCG_CARD_ATTACHMENT" => Some("附着效果状态"),
            "GCG_TAG_ELEMENT_CRYO" => Some("冰元素"),
            "GCG_TAG_ELEMENT_HYDRO" => Some("水元素"),
            "GCG_TAG_ELEMENT_PYRO" => Some("火元素"),
            "GCG_TAG_ELEMENT_ELECTRO" => Some("雷元素"),
            "GCG_TAG_ELEMENT_ANEMO" => Some("风元素"),
            "GCG_TAG_ELEMENT_GEO" => Some("岩元素"),
            "GCG_TAG_ELEMENT_DENDRO" => Some("草元素"),
            "GCG_TAG_NATION_MONDSTADT" => Some("蒙德"),
            "GCG_TAG_NATION_LIYUE" => Some("璃月"),
            "GCG_TAG_NATION_INAZUMA" => Some("稻妻"),
            "GCG_TAG_NATION_SUMERU" => Some("须弥"),
            "GCG_TAG_NATION_FONTAINE" => Some("枫丹"),
            "GCG_TAG_NATION_NATLAN" => Some("纳塔"),
            "GCG_TAG_NATION_NODKRAI" => Some("挪德卡莱"),
            "GCG_TAG_NATION_SNEZHNAYA" => Some("至冬"),
            "GCG_TAG_NATION_KHAENRIAH" => Some("坎瑞亚"),
            "GCG_TAG_NATION_COSMIC_CALAMITY" => Some("寰宇劫灭"),
            "GCG_TAG_HEXENZIRKEL" => Some("魔导"),
            "GCG_TAG_CAMP_EREMITE" => Some("镀金旅团"),
            "GCG_TAG_CAMP_FATUI" => Some("愚人众"),
            "GCG_TAG_CAMP_MONSTER" => Some("魔物"),
            "GCG_TAG_CAMP_SACREAD" => Some("圣骸兽"),
            "GCG_TAG_CAMP_HILICHURL" => Some("丘丘人"),
            "GCG_TAG_CAMP_KAIRAGI" => Some("海乱鬼"),
            "GCG_TAG_ARKHE_PNEUMA" => Some("始基力：荒性"),
            "GCG_TAG_ARKHE_OUSIA" => Some("始基力：芒性"),
            "GCG_TAG_WEAPON" => Some("武器"),
            "GCG_TAG_WEAPON_BOW" => Some("弓"),
            "GCG_TAG_WEAPON_SWORD" => Some("单手剑"),
            "GCG_TAG_WEAPON_CLAYMORE" => Some("双手剑"),
            "GCG_TAG_WEAPON_POLE" => Some("长柄武器"),
            "GCG_TAG_WEAPON_CATALYST" => Some("法器"),
            "GCG_TAG_WEAPON_NONE" => Some("其它武器"),
            "GCG_TAG_ARTIFACT" => Some("圣遗物"),
            "GCG_TAG_TALENT" => Some("天赋"),
            "GCG_TAG_VEHICLE" => Some("特技"),
            "GCG_TAG_LEGEND" => Some("秘传"),
            "GCG_TAG_FOOD" => Some("料理"),
            "GCG_TAG_RESONANCE" => Some("元素共鸣"),
            "GCG_TAG_PLACE" => Some("场地"),
            "GCG_TAG_ALLY" => Some("伙伴"),
            "GCG_TAG_ITEM" => Some("道具"),
            "GCG_TAG_CARD_BLESSING" => Some("元素幻变"),
            "GCG_TAG_PREPARE_SKILL" => Some("准备技能"),
            "GCG_TAG_NYX_STATE" => Some("夜魂态"),
            "GCG_TAG_SHEILD" => Some("护盾"),
            "GCG_TAG_SUB_HURT" => Some("减伤"),
            "GCG_TAG_DENDRO_PRODUCE" => Some("草元素产物"),
            "GCG_TAG_FALL_ATTACK" => Some("普通攻击视为下落攻击"),
            "GCG_TAG_FORBIDDEN_ATTACK" => Some("无法行动"),
            "GCG_TAG_IMMUNE_CONTROL" => Some("免疫控制"),
            "GCG_TAG_IMMUNE_FREEZING" => Some("免疫冻结"),
            "GCG_TAG_SLOWLY" => Some("战斗行动"),
            "GCG_TAG_NATION_SIMULANKA" => Some("希穆兰卡"),
            "GCG_TAG_ADVENTURE_PLACE" => Some("冒险地点"),
            _ => None,
        },
        Language::EN => match tag {
            "GCG_RULE_EXPLANATION" => Some("Detailed Rules"),
            "GCG_SKILL_TAG_A" => Some("Normal Attack"),
            "GCG_SKILL_TAG_E" => Some("Elemental Skill"),
            "GCG_SKILL_TAG_Q" => Some("Elemental Burst"),
            "GCG_SKILL_TAG_PASSIVE" => Some("Passive Skill"),
            "GCG_SKILL_TAG_VEHICLE" => Some("Technique"),
            "GCG_CARD_EVENT" => Some("Event Card"),
            "GCG_CARD_ONSTAGE" => Some("Combat Status"),
            "GCG_CARD_STATE" => Some("Status"),
            "GCG_CARD_SUMMON" => Some("Summon"),
            "GCG_CARD_ASSIST" => Some("Support Card"),
            "GCG_CARD_MODIFY" => Some("Equipment Card"),
            "GCG_CARD_ATTACHMENT" => Some("Attachment Status"),
            "GCG_TAG_ELEMENT_CRYO" => Some("Cryo"),
            "GCG_TAG_ELEMENT_HYDRO" => Some("Hydro"),
            "GCG_TAG_ELEMENT_PYRO" => Some("Pyro"),
            "GCG_TAG_ELEMENT_ELECTRO" => Some("Electro"),
            "GCG_TAG_ELEMENT_ANEMO" => Some("Anemo"),
            "GCG_TAG_ELEMENT_GEO" => Some("Geo"),
            "GCG_TAG_ELEMENT_DENDRO" => Some("Dendro"),
            "GCG_TAG_NATION_MONDSTADT" => Some("Mondstadt"),
            "GCG_TAG_NATION_LIYUE" => Some("Liyue"),
            "GCG_TAG_NATION_INAZUMA" => Some("Inazuma"),
            "GCG_TAG_NATION_SUMERU" => Some("Sumeru"),
            "GCG_TAG_NATION_FONTAINE" => Some("Fontaine"),
            "GCG_TAG_NATION_NATLAN" => Some("Natlan"),
            "GCG_TAG_NATION_NODKRAI" => Some("Nod-Krai"),
            "GCG_TAG_NATION_SNEZHNAYA" => Some("Snezhnaya"),
            "GCG_TAG_NATION_KHAENRIAH" => Some("Khaenri'ah"),
            "GCG_TAG_NATION_COSMIC_CALAMITY" => Some("Cosmic Calamity"),
            "GCG_TAG_HEXENZIRKEL" => Some("Hexerei"),
            "GCG_TAG_CAMP_EREMITE" => Some("The Eremites"),
            "GCG_TAG_CAMP_FATUI" => Some("Fatui"),
            "GCG_TAG_CAMP_MONSTER" => Some("Monster"),
            "GCG_TAG_CAMP_SACREAD" => Some("Consecrated Beast"),
            "GCG_TAG_CAMP_HILICHURL" => Some("Hilichurl"),
            "GCG_TAG_CAMP_KAIRAGI" => Some("Kairagi"),
            "GCG_TAG_ARKHE_PNEUMA" => Some("Arkhe: Ousia"),
            "GCG_TAG_ARKHE_OUSIA" => Some("Arkhe: Pneuma"),
            "GCG_TAG_WEAPON" => Some("Weapon"),
            "GCG_TAG_WEAPON_BOW" => Some("Bow"),
            "GCG_TAG_WEAPON_SWORD" => Some("Sword"),
            "GCG_TAG_WEAPON_CLAYMORE" => Some("Claymore"),
            "GCG_TAG_WEAPON_POLE" => Some("Polearm"),
            "GCG_TAG_WEAPON_CATALYST" => Some("Catalyst"),
            "GCG_TAG_WEAPON_NONE" => Some("Other Weapons"),
            "GCG_TAG_ARTIFACT" => Some("Artifact"),
            "GCG_TAG_TALENT" => Some("Talent"),
            "GCG_TAG_VEHICLE" => Some("Technique"),
            "GCG_TAG_LEGEND" => Some("Arcane Legend"),
            "GCG_TAG_FOOD" => Some("Food"),
            "GCG_TAG_RESONANCE" => Some("Elemental Resonance"),
            "GCG_TAG_PLACE" => Some("Location"),
            "GCG_TAG_ALLY" => Some("Companion"),
            "GCG_TAG_ITEM" => Some("Item"),
            "GCG_TAG_CARD_BLESSING" => Some("Elemental Transfiguration"),
            "GCG_TAG_PREPARE_SKILL" => Some("Preparing Skill"),
            "GCG_TAG_NYX_STATE" => Some("Nightsoul State"),
            "GCG_TAG_SHEILD" => Some("Sheild"),
            "GCG_TAG_SUB_HURT" => Some("Damage Reduction"),
            "GCG_TAG_DENDRO_PRODUCE" => Some("Dendro Construct"),
            "GCG_TAG_FALL_ATTACK" => Some("Normal Attacks count as Plunging Attacks"),
            "GCG_TAG_FORBIDDEN_ATTACK" => Some("Unable to Act"),
            "GCG_TAG_IMMUNE_CONTROL" => Some("Immune to Disables"),
            "GCG_TAG_IMMUNE_FREEZING" => Some("Immune to Frozen"),
            "GCG_TAG_SLOWLY" => Some("Combat Action"),
            "GCG_TAG_NATION_SIMULANKA" => Some("Simulanka"),
            "GCG_TAG_ADVENTURE_PLACE" => Some("Adventure Spot"),
            _ => None,
        },
    }
}

pub fn debug_tag_text(lang: Language, tag: &str) -> Option<&'static str> {
    match lang {
        Language::CHS => match tag {
            "GCG_TAG_NON_DISCOVERABLE" => Some("不可发现"),
            "GCG_DATA_HIDDEN" => Some("隐藏"),
            "GCG_DATA_REMAIN" => Some("击倒保留"),
            "GCG_TOKEN_ICON_BARRIER_SHIELD" => Some("ICON_BARRIER"),
            "GCG_TOKEN_ICON_CLOCK" => Some("ICON_CLOCK"),
            "GCG_TOKEN_ICON_HOURGLASS" => Some("ICON_HOURGLASS"),
            _ => None,
        },
        Language::EN => None,
    }
}

pub fn type_tag_img_name(tag: &str) -> Option<&'static str> {
    match tag {
        "GCG_CARD_EVENT" => Some("Custom_ActionCard"),
        "GCG_CARD_ONSTAGE" => Some("Custom_Summon"),
        "GCG_CARD_STATE" => Some("Custom_Summon"),
        "GCG_CARD_SUMMON" => Some("Custom_Summon"),
        "GCG_CARD_ASSIST" => Some("Custom_ActionCard"),
        "GCG_CARD_MODIFY" => Some("Custom_ActionCard"),
        "GCG_TAG_ELEMENT_CRYO" => Some("Element_Ice"),
        "GCG_TAG_ELEMENT_HYDRO" => Some("Element_Water"),
        "GCG_TAG_ELEMENT_PYRO" => Some("Element_Fire"),
        "GCG_TAG_ELEMENT_ELECTRO" => Some("Element_Electric"),
        "GCG_TAG_ELEMENT_ANEMO" => Some("Element_Wind"),
        "GCG_TAG_ELEMENT_GEO" => Some("Element_Rock"),
        "GCG_TAG_ELEMENT_DENDRO" => Some("Element_Grass"),
        "GCG_TAG_NATION_MONDSTADT" => Some("Faction_Mondstadt"),
        "GCG_TAG_NATION_LIYUE" => Some("Faction_Liyue"),
        "GCG_TAG_NATION_INAZUMA" => Some("Faction_Inazuma"),
        "GCG_TAG_NATION_SUMERU" => Some("Faction_Sumeru"),
        "GCG_TAG_NATION_FONTAINE" => Some("Faction_Fontaine"),
        "GCG_TAG_NATION_NATLAN" => Some("Faction_Natlan"),
        "GCG_TAG_NATION_NODKRAI" => Some("Faction_NodKrai"),
        "GCG_TAG_NATION_SNEZHNAYA" => Some("Faction_Snezhnaya"),
        "GCG_TAG_NATION_COSMIC_CALAMITY" => Some("Faction_CosmicCalamity"),
        "GCG_TAG_HEXENZIRKEL" => Some("Hexenzirkel"),
        "GCG_TAG_CAMP_EREMITE" => Some("Faction_Eremite"),
        "GCG_TAG_CAMP_FATUI" => Some("Faction_Fatui"),
        "GCG_TAG_CAMP_MONSTER" => Some("Faction_Monster"),
        "GCG_TAG_CAMP_SACREAD" => Some("Faction_Sacred"),
        "GCG_TAG_CAMP_HILICHURL" => Some("Faction_Hili"),
        "GCG_TAG_ARKHE_PNEUMA" => Some("Faction_Pneuma"),
        "GCG_TAG_ARKHE_OUSIA" => Some("Faction_Ousia"),
        "GCG_TAG_WEAPON" => Some("Card_Weapon"),
        "GCG_TAG_WEAPON_BOW" => Some("Weapon_Bow"),
        "GCG_TAG_WEAPON_SWORD" => Some("Weapon_Sword"),
        "GCG_TAG_WEAPON_CLAYMORE" => Some("Weapon_Claymore"),
        "GCG_TAG_WEAPON_POLE" => Some("Weapon_Polearm"),
        "GCG_TAG_WEAPON_CATALYST" => Some("Weapon_Catalyst"),
        "GCG_TAG_WEAPON_NONE" => Some("Weapon_None"),
        "GCG_TAG_ARTIFACT" => Some("Card_Relic"),
        "GCG_TAG_TALENT" => Some("Card_Talent"),
        "GCG_TAG_VEHICLE" => Some("Card_Vehicle"),
        "GCG_TAG_LEGEND" => Some("Card_Legend"),
        "GCG_TAG_FOOD" => Some("Card_Food"),
        "GCG_TAG_RESONANCE" => Some("Card_Sync"),
        "GCG_TAG_PLACE" => Some("Card_Location"),
        "GCG_TAG_ALLY" => Some("Card_Ally"),
        "GCG_TAG_ITEM" => Some("Card_Item"),
        "GCG_TAG_CARD_BLESSING" => Some("Card_Blessing"),
        "GCG_TAG_SLOWLY" => Some("Card_CombatAction"),
        "GCG_TAG_NATION_SIMULANKA" => Some("Card_Simulanka"),
        "GCG_TAG_ADVENTURE_PLACE" => Some("Card_Adventure"),
        _ => None,
    }
}

pub fn tag_image_path(tag: &str) -> Option<String> {
    let name = type_tag_img_name(tag)?;
    if tag.starts_with("GCG_TAG_ELEMENT_") {
        Some(format!("assets/tags/UI_Gcg_Buff_Common_{name}.png"))
    } else {
        Some(format!("assets/tags/UI_Gcg_Tag_{name}.png"))
    }
}

pub fn element_tag_to_keyword_id(tag: &str) -> Option<i64> {
    match tag {
        "GCG_TAG_ELEMENT_CRYO" => Some(301),
        "GCG_TAG_ELEMENT_HYDRO" => Some(302),
        "GCG_TAG_ELEMENT_PYRO" => Some(303),
        "GCG_TAG_ELEMENT_ELECTRO" => Some(304),
        "GCG_TAG_ELEMENT_ANEMO" => Some(305),
        "GCG_TAG_ELEMENT_GEO" => Some(306),
        "GCG_TAG_ELEMENT_DENDRO" => Some(307),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy)]
pub enum DescriptionIconDef {
    Image(&'static str),
    TagIcon(&'static str),
}

pub fn description_icon_image(id: i64) -> Option<DescriptionIconDef> {
    match id {
        4007 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Shield.png")),
        2100 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Element_Physics.png")),
        2101 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Element_Ice.png")),
        2102 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Element_Water.png")),
        2103 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Element_Fire.png")),
        2104 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Element_Electric.png")),
        2105 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Element_Wind.png")),
        2106 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Element_Rock.png")),
        2107 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Element_Grass.png")),
        1101 => Some(DescriptionIconDef::Image("assets/UI_Gcg_DiceL_Ice.png")),
        1102 => Some(DescriptionIconDef::Image("assets/UI_Gcg_DiceL_Water.png")),
        1103 => Some(DescriptionIconDef::Image("assets/UI_Gcg_DiceL_Fire.png")),
        1104 => Some(DescriptionIconDef::Image("assets/UI_Gcg_DiceL_Elec.png")),
        1105 => Some(DescriptionIconDef::Image("assets/UI_Gcg_DiceL_Wind.png")),
        1106 => Some(DescriptionIconDef::Image("assets/UI_Gcg_DiceL_Rock.png")),
        1107 => Some(DescriptionIconDef::Image("assets/UI_Gcg_DiceL_Grass.png")),
        1108 => Some(DescriptionIconDef::Image("assets/UI_Gcg_DiceL_Same.png")),
        1109 => Some(DescriptionIconDef::Image("assets/UI_Gcg_DiceL_Diff.png")),
        1110 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Energy.png")),
        1111 => Some(DescriptionIconDef::Image("assets/UI_Gcg_DiceL_Any.png")),
        1112 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Legend.png")),
        4008 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Fighting_Spirit.png")),
        4009 => Some(DescriptionIconDef::Image("assets/UI_Gcg_Keyword_Energy_SKK.png")),
        3003 => Some(DescriptionIconDef::TagIcon("GCG_TAG_WEAPON")),
        3004 => Some(DescriptionIconDef::TagIcon("GCG_TAG_ARTIFACT")),
        3006 => Some(DescriptionIconDef::TagIcon("GCG_TAG_TALENT")),
        3007 => Some(DescriptionIconDef::TagIcon("GCG_TAG_LEGEND")),
        3008 => Some(DescriptionIconDef::TagIcon("GCG_TAG_VEHICLE")),
        3101 => Some(DescriptionIconDef::TagIcon("GCG_TAG_FOOD")),
        3102 => Some(DescriptionIconDef::TagIcon("GCG_TAG_ITEM")),
        3103 => Some(DescriptionIconDef::TagIcon("GCG_TAG_ALLY")),
        3104 => Some(DescriptionIconDef::TagIcon("GCG_TAG_PLACE")),
        3200 => Some(DescriptionIconDef::TagIcon("GCG_TAG_WEAPON_NONE")),
        3201 => Some(DescriptionIconDef::TagIcon("GCG_TAG_WEAPON_CATALYST")),
        3202 => Some(DescriptionIconDef::TagIcon("GCG_TAG_WEAPON_BOW")),
        3203 => Some(DescriptionIconDef::TagIcon("GCG_TAG_WEAPON_CLAYMORE")),
        3204 => Some(DescriptionIconDef::TagIcon("GCG_TAG_WEAPON_POLE")),
        3205 => Some(DescriptionIconDef::TagIcon("GCG_TAG_WEAPON_SWORD")),
        3401 => Some(DescriptionIconDef::TagIcon("GCG_TAG_NATION_MONDSTADT")),
        3402 => Some(DescriptionIconDef::TagIcon("GCG_TAG_NATION_LIYUE")),
        3403 => Some(DescriptionIconDef::TagIcon("GCG_TAG_NATION_INAZUMA")),
        3404 => Some(DescriptionIconDef::TagIcon("GCG_TAG_NATION_SUMERU")),
        3405 => Some(DescriptionIconDef::TagIcon("GCG_TAG_NATION_FONTAINE")),
        3406 => Some(DescriptionIconDef::TagIcon("GCG_TAG_NATION_NATLAN")),
        3407 => Some(DescriptionIconDef::TagIcon("GCG_TAG_NATION_NODKRAI")),
        3408 => Some(DescriptionIconDef::TagIcon("GCG_TAG_NATION_SNEZHNAYA")),
        3501 => Some(DescriptionIconDef::TagIcon("GCG_TAG_CAMP_FATUI")),
        3502 => Some(DescriptionIconDef::TagIcon("GCG_TAG_CAMP_HILICHURL")),
        3503 => Some(DescriptionIconDef::TagIcon("GCG_TAG_CAMP_MONSTER")),
        3504 => Some(DescriptionIconDef::TagIcon("GCG_TAG_ARKHE_PNEUMA")),
        3505 => Some(DescriptionIconDef::TagIcon("GCG_TAG_ARKHE_OUSIA")),
        3901 => Some(DescriptionIconDef::TagIcon("GCG_TAG_ADVENTURE_PLACE")),
        _ => None,
    }
}

pub fn keyword_color(id: i64) -> Option<&'static str> {
    match id {
        310 => Some("#d8b456"),
        100 => Some("#d9b253"),
        101 | 201 | 211 | 301 => Some("#63bacd"),
        102 | 202 | 212 | 302 => Some("#488ccb"),
        103 | 203 | 213 | 303 => Some("#d6684b"),
        104 | 204 | 214 | 304 => Some("#917ce8"),
        105 | 215 | 305 => Some("#5ca8a6"),
        106 | 216 | 306 => Some("#d29d5d"),
        107 | 207 | 217 | 307 => Some("#88b750"),
        _ => None,
    }
}

pub fn damage_keyword_id(damage_type: &str) -> Option<i64> {
    match damage_type {
        "GCG_ELEMENT_PHYSIC" => Some(100),
        "GCG_ELEMENT_CRYO" => Some(101),
        "GCG_ELEMENT_HYDRO" => Some(102),
        "GCG_ELEMENT_PYRO" => Some(103),
        "GCG_ELEMENT_ELECTRO" => Some(104),
        "GCG_ELEMENT_ANEMO" => Some(105),
        "GCG_ELEMENT_GEO" => Some(106),
        "GCG_ELEMENT_DENDRO" => Some(107),
        _ => None,
    }
}

pub fn adjustment_subject_label(lang: Language, subject: &str) -> &str {
    match lang {
        Language::CHS => match subject {
            "self" => "自身",
            "normalAttack" => "普通攻击",
            "elementalSkill" => "元素战技",
            "elementalBurst" => "元素爆发",
            "passiveSkill" => "被动技能",
            "prepareSkill" => "准备技能",
            "talent" => "天赋牌",
            "technique" => "特技",
            "techniqueCard" => "特技牌",
            "summon" => "召唤物",
            "status" => "状态",
            "combatStatus" => "出战状态",
            "relatedCard" => "衍生卡牌",
            other => other,
        },
        Language::EN => match subject {
            "self" => "Self",
            "normalAttack" => "Normal Attack",
            "elementalSkill" => "Elemental Skill",
            "elementalBurst" => "Elemental Burst",
            "passiveSkill" => "Passive Skill",
            "prepareSkill" => "Prepare Skill",
            "talent" => "Talent Card",
            "technique" => "Technique",
            "techniqueCard" => "Technique Card",
            "summon" => "Summon",
            "status" => "Status",
            "combatStatus" => "Combat Status",
            "relatedCard" => "Related Card",
            other => other,
        },
    }
}

pub fn adjustment_type_label(lang: Language, adj_type: &str) -> &str {
    match lang {
        Language::CHS => match adj_type {
            "hp" => "初始最大生命值",
            "cost" => "所需元素骰费用",
            "effect" => "效果",
            "damage" => "伤害",
            "usage" => "可用次数",
            "duration" => "持续回合",
            other => other,
        },
        Language::EN => match adj_type {
            "hp" => "Initial Max HP",
            "cost" => "Elemental Dice cost",
            "effect" => "Effect",
            "damage" => "DMG",
            "usage" => "Usage(s)",
            "duration" => "Duration",
            other => other,
        },
    }
}

pub fn version_replace_str(main_ver: &str, lang: Language) -> Option<&'static str> {
    match (main_ver, lang) {
        ("6.0", Language::CHS) => Some("「月之一」"),
        ("6.0", Language::EN) => Some("Luna I"),
        ("6.1", Language::CHS) => Some("「月之二」"),
        ("6.1", Language::EN) => Some("Luna II"),
        ("6.2", Language::CHS) => Some("「月之三」"),
        ("6.2", Language::EN) => Some("Luna III"),
        ("6.3", Language::CHS) => Some("「月之四」"),
        ("6.3", Language::EN) => Some("Luna IV"),
        ("6.4", Language::CHS) => Some("「月之五」"),
        ("6.4", Language::EN) => Some("Luna V"),
        ("6.5", Language::CHS) => Some("「月之六」"),
        ("6.5", Language::EN) => Some("Luna VI"),
        ("6.6", Language::CHS) => Some("「月之七」"),
        ("6.6", Language::EN) => Some("Luna VII"),
        ("6.7", Language::CHS) => Some("「月之八」"),
        ("6.7", Language::EN) => Some("Luna VIII"),
        _ => None,
    }
}

pub fn adventure_place_additional_desc(lang: Language) -> &'static str {
    match lang {
        Language::CHS => "（「{SPRITE_PRESET#3901}冒险地点」只能通过$[K66]生成，无法加入牌组）",
        Language::EN => "(You cannot add {SPRITE_PRESET#3901}$[K66] Spot to your deck)",
    }
}

pub fn related_entities(id: i64) -> &'static [i64] {
    match id {
        1606 => &[111],
        331702 => &[115, 116, 117, 303173, 303174, 303175],
        312043 => &[171],
        1102 => &[111022],
        1104 => &[111042],
        1105 => &[111053, 111054],
        1107 => &[111072],
        1112 => &[111123],
        1115 => &[111156, 111157, 111158],
        1117 => &[111173, 111174, 111175],
        1202 => &[112023],
        1204 => &[112044, 112045],
        1207 => &[112073],
        1210 => &[112103],
        1213 => &[112135, 112136],
        1303 => &[113032],
        1305 => &[113053],
        1306 => &[113062],
        1309 => &[113094],
        1311 => &[113113],
        1313 => &[113134],
        1315 => &[113157, 113158],
        1401 => &[114012],
        1403 => &[114033, 114034],
        1405 => &[114052, 114054],
        1408 => &[114082],
        1410 => &[114103],
        1412 => &[114122],
        1415 => &[114155],
        1501 => &[115012],
        1503 => &[115032, 115033],
        1504 => &[115042],
        1505 => &[115050, 115053, 115054, 115055, 115056, 115057, 115058, 115059],
        1506 => &[115062],
        1508 => &[115083],
        1509 => &[115096],
        1510 => &[115103],
        1511 => &[115118],
        1513 => &[115131],
        1605 => &[116052],
        1607 => &[116074],
        1609 => &[116097, 116098],
        1611 => &[116114, 116115, 116116, 116117, 216114, 216115, 216116, 216117],
        1701 => &[117012, 117013],
        1703 => &[117033, 117034, 117035, 117036],
        1704 => &[117042],
        1705 => &[117054, 117056],
        1708 => &[117083],
        1710 => &[117104],
        311305 => &[121013],
        2202 => &[122022],
        2203 => &[122037],
        2204 => &[122042],
        2206 => &[122062, 122063, 122064],
        2302 => &[123026],
        2305 => &[123052],
        2401 => &[124011, 124012],
        2404 => &[124044],
        2406 => &[124062],
        2503 => &[125031, 125032],
        2702 => &[127023, 127024, 127025, 127028, 127029],
        211141 => &[211142],
        212061 => &[212062],
        223051 => &[223052],
        330001 => &[300001],
        330004 => &[300002],
        330006 => &[300003],
        330007 => &[300004],
        330009 => &[300005, 106, 100001],
        330010 => &[300007],
        321018 => &[301018],
        321020 => &[301022],
        321022 => &[301023],
        321026 => &[301024],
        321030 => &[301032, 301037],
        321033 => &[301040],
        321040 => &[301042],
        311402 => &[301101],
        311206 => &[301103],
        311406 => &[301104],
        311306 => &[301105, 301106],
        311507 => &[301107],
        311108 => &[301108],
        311307 => &[301109],
        311109 => &[301111],
        311110 => &[301112],
        311112 => &[301113],
        312012 => &[301203],
        312030 => &[301204],
        312033 => &[301205],
        312035 => &[301206],
        312039 => &[301207],
        312037 => &[301208],
        312027 => &[301209],
        312041 => &[301210],
        313004 => &[301301],
        313008 => &[301303, 301305],
        313007 => &[301304],
        313009 => &[301307, 301308],
        332021 => &[302021],
        322025 => &[302204],
        322027 => &[302216, 302217, 302219],
        323003 => &[302303],
        331005 => &[303053],
        331102 => &[303112],
        331302 => &[303132],
        331502 => &[303133, 303134, 303136],
        331602 => &[303162],
        331801 => &[303181],
        331802 => &[303182],
        331807 => &[303183, 303184],
        332002 => &[303202],
        303205 => &[303205],
        332006 => &[303206],
        332007 => &[303207],
        332015 => &[303211, 303212, 303213, 303214],
        332018 => &[303220],
        332022 => &[303222],
        332023 => &[303223],
        332024 => &[303224, 303232],
        332025 => &[303225],
        332026 => &[303226],
        332028 => &[303228],
        332029 => &[303229],
        332031 => &[303231],
        332036 => &[303236],
        332037 => &[303237],
        332042 => &[303238],
        332045 => &[303239],
        332048 => &[303241, 303242],
        332050 => &[303243],
        332049 => &[303244],
        332058 => &[303247],
        2704 => &[303300],
        333001 => &[303301],
        333002 => &[303302],
        333003 => &[303303],
        333004 => &[303304],
        333007 => &[303305],
        333008 => &[303306],
        333009 => &[303307],
        333010 => &[303308],
        333011 => &[303309],
        333012 => &[303310],
        333013 => &[303311],
        333014 => &[303312],
        333015 => &[303313],
        333016 => &[303314],
        333018 => &[303315],
        333020 => &[303317, 303318, 303319, 303320],
        333027 => &[303321],
        333028 => &[303322],
        333029 => &[303323],
        333030 => &[172, 209],
        2605 => &[126054],
        330013 => &[300010],
        1712 => &[117122],
        2105 => &[221052, 221053, 221054, 221055, 221056, 221057],
        332064 => &[303248],
        332063 => &[303249],
        333031 => &[303324],
        213171 => &[113173, 113174],
        212032 => &[212033],
        215032 => &[215033],
        332066 => &[303250],
        330014 => &[300011, 300012],
        212171 => &[112173],
        _ => &[],
    }
}

pub fn card_face_source(
    card_face: Option<&str>,
    card_face_url: Option<&str>,
    name: &str,
) -> ImageSource {
    if let Some(cf) = card_face.filter(|s| !s.is_empty()) {
        ImageSource::RemoteRaw(cf.to_string())
    } else if let Some(url) = card_face_url.filter(|s| !s.is_empty()) {
        ImageSource::RemoteUrl(url.to_string())
    } else {
        ImageSource::Placeholder {
            w: 420,
            h: 720,
            label: name.to_string(),
        }
    }
}

pub fn icon_source(
    buff_icon: Option<&str>,
    icon: Option<&str>,
    buff_icon_url: Option<&str>,
    icon_url: Option<&str>,
    item_type: Option<&str>,
    name: &str,
) -> ImageSource {
    if let Some(bi) = buff_icon.filter(|s| !s.is_empty()) {
        ImageSource::RemoteRaw(bi.to_string())
    } else if let Some(ic) = icon.filter(|s| !s.is_empty()) {
        ImageSource::RemoteRaw(ic.to_string())
    } else if let Some(u) = buff_icon_url.filter(|s| !s.is_empty()) {
        ImageSource::RemoteUrl(u.to_string())
    } else if let Some(u) = icon_url.filter(|s| !s.is_empty()) {
        ImageSource::RemoteUrl(u.to_string())
    } else if let Some(tag_path) = item_type.and_then(tag_image_path) {
        ImageSource::LocalAsset(tag_path)
    } else {
        ImageSource::Placeholder {
            w: 128,
            h: 128,
            label: name.to_string(),
        }
    }
}
