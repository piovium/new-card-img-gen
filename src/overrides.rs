use crate::model::{AllRawData, Language};

pub fn resolve_override_version(version: &str, latest_version: &str) -> String {
    if version == "latest" {
        latest_version.to_string()
    } else if version == "beta" || version.ends_with("-beta") {
        "v9999.0.0".to_string()
    } else {
        version.to_string()
    }
}

#[allow(dead_code)]
fn satisfies_version(version: &str, range: &str) -> bool {
    let ver_str = version.strip_prefix('v').unwrap_or(version);
    let Ok(ver) = semver::Version::parse(ver_str) else {
        return false;
    };
    let Ok(req) = semver::VersionReq::parse(range) else {
        return false;
    };
    req.matches(&ver)
}

pub fn delicate_fighting_spirit(before: &str) -> String {
    before
        .replace("战意", "<color=#D8B456FF>{SPRITE_PRESET#4008}战意</color>")
        .replace(
            "Fighting Spirit",
            "<color=#D8B456FF>{SPRITE_PRESET#4008}Fighting Spirit</color>",
        )
}

pub fn delicate_serpents_subtlety(before: &str) -> String {
    before
        .replace(
            "蛇之狡谋",
            "<color=#543BA7FF>{SPRITE_PRESET#4009}蛇之狡谋</color>",
        )
        .replace(
            "Serpent's Subtlety",
            "<color=#543BA7FF>{SPRITE_PRESET#4009}Serpent's Subtlety</color>",
        )
}

pub fn apply_overrides(data: &mut AllRawData, _resolved_version: &str, language: Language) {
    // Character overrides
    for ch in &mut data.characters {
        match ch.id {
            1315 => {
                // 玛薇卡
                for sk in &mut ch.skills {
                    if sk.id == 13153 {
                        sk.raw_description = delicate_fighting_spirit(&sk.raw_description);
                    } else if sk.id == 13154 {
                        sk.raw_description = delicate_fighting_spirit(&sk.raw_description)
                            .replace("<color=#FFFFFFFF>充能</color>", "$[K310]")
                            .replace("<color=#FFFFFFFF>Energy</color>", "$[K310]");
                    }
                }
            }
            1316 => {
                // 嘉明
                for sk in &mut ch.skills {
                    if sk.id == 13164 {
                        match language {
                            Language::CHS => {
                                sk.raw_description =
                                    sk.raw_description.replace("。", "，此技能视为$[K52]。");
                            }
                            Language::EN => {
                                sk.raw_description.push_str(" This Skill is considered a $[K52].");
                            }
                        }
                    }
                }
            }
            1116 => {
                // 丝柯克
                for sk in &mut ch.skills {
                    if sk.id == 11162 || sk.id == 11163 {
                        sk.raw_description = delicate_serpents_subtlety(&sk.raw_description);
                    } else if sk.id == 11164 {
                        sk.raw_description = delicate_serpents_subtlety(&sk.raw_description)
                            .replace("充能", "$[K310]")
                            .replace("Energy", "$[K310]");
                    }
                }
            }
            6605 => {
                // 丝柯克 翻面
                for sk in &mut ch.skills {
                    if sk.id == 11165 {
                        sk.raw_description = delicate_serpents_subtlety(&sk.raw_description);
                    }
                }
            }
            1712 => {
                // 奈芙尔
                for sk in &mut ch.skills {
                    if sk.id == 17126 {
                        match language {
                            Language::CHS => {
                                sk.raw_description.push_str(
                                    "\\n使用此技能不会获得<color=#FFFFFFFF>{SPRITE_PRESET#1110}充能</color>。",
                                );
                            }
                            Language::EN => {
                                sk.raw_description.push_str(
                                    "\\nUsing this skill will not grant <color=#FFFFFFFF>{SPRITE_PRESET#1110}Energy</color>.",
                                );
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // Entity overrides
    for ent in &mut data.entities {
        match ent.id {
            113163 => {
                ent.tags.clear();
            }
            114142 => {
                ent.raw_description = ent.raw_description.replace("$[C113151]", "$[C114141]");
            }
            111161..=111163 => {
                ent.raw_description = delicate_serpents_subtlety(&ent.raw_description);
            }
            212111 => {
                ent.raw_description = ent.raw_description.replace("$[S12123]", "$[S12112]");
            }
            321032 if language == Language::CHS => {
                ent.raw_description = ent.raw_description.replace("</color>：", "：</color>");
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CharacterRawData, EntityRawData, SkillRawData};

    #[test]
    fn test_overrides_mavuika_and_entities() {
        let mut data = AllRawData {
            characters: vec![CharacterRawData {
                id: 1315,
                skills: vec![
                    SkillRawData {
                        id: 13153,
                        raw_description: "获得战意".to_string(),
                        ..Default::default()
                    },
                    SkillRawData {
                        id: 13154,
                        raw_description: "战意和<color=#FFFFFFFF>充能</color>".to_string(),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }],
            entities: vec![
                EntityRawData {
                    id: 113163,
                    tags: vec!["GCG_TAG_PREPARE_SKILL".to_string()],
                    ..Default::default()
                },
                EntityRawData {
                    id: 321032,
                    raw_description: "<color=#FFFFFFFF>效果</color>：测试".to_string(),
                    ..Default::default()
                },
            ],
            keywords: vec![],
        };

        apply_overrides(&mut data, "v7.2.0", Language::CHS);
        assert_eq!(
            data.characters[0].skills[0].raw_description,
            "获得<color=#D8B456FF>{SPRITE_PRESET#4008}战意</color>"
        );
        assert_eq!(
            data.characters[0].skills[1].raw_description,
            "<color=#D8B456FF>{SPRITE_PRESET#4008}战意</color>和$[K310]"
        );
        assert!(data.entities[0].tags.is_empty());
        assert_eq!(
            data.entities[1].raw_description,
            "<color=#FFFFFFFF>效果：</color>测试"
        );
    }
}
