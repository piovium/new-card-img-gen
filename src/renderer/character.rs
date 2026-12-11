use crate::constants::{special_energy, AVATAR_CARD_ENERGY, AVATAR_CARD_HP, TITLE_ICON};
use crate::gfx::blur::draw_drop_shadow;
use crate::gfx::text::LaidOutText;
use crate::gfx::{hex_color, rem, Canvas, FitMode};
use crate::model::ParsedCharacter;
use crate::renderer::card_face::{paint_card_face, CardFaceSpec};
use crate::renderer::code_block::MeasuredCodeBlock;
use crate::renderer::shared::RenderEnv;
use crate::renderer::skill_box::{MeasuredDebugBox, MeasuredSkillBox};
use crate::renderer::tag::{layout_wrapped_tags, MeasuredTag, TagKind};
use tiny_skia::{Color, Transform};

pub struct MeasuredCharacter {
    character: ParsedCharacter,
    pub total_height: f32,
    header_height: f32,
    title_layout: LaidOutText,
    title_box_h: f32,
    tags: Vec<(MeasuredTag, f32, f32)>,
    tags_height: f32,
    story_layout: Option<LaidOutText>,
    first_skill: Option<MeasuredSkillBox>,
    other_skills: Vec<MeasuredSkillBox>,
    debug_box: Option<MeasuredDebugBox>,
    code_block: Option<MeasuredCodeBlock>,
}

impl MeasuredCharacter {
    pub fn measure(env: &mut RenderEnv<'_>, ch: &ParsedCharacter, max_width: f32) -> Self {
        let card_cont_w = rem(38.0); // 608px
        let card_cont_h = rem(51.0); // 816px
        let info_w = (max_width - card_cont_w).max(200.0);

        // .character-title-wrapper margin-top: 11rem
        // .character-title: margin-left: 0.5rem, min-height: 8rem, padding-left: 8rem, padding-top: 0.75rem, font-size: 5rem, line-height: 1.1
        let title_items = env.build_title_with_badges(
            &ch.raw.name,
            ch.raw.id,
            ch.raw.since_version.as_deref(),
            hex_color("#716864"),
            -rem(0.1),
        );
        let title_text_w = (info_w - rem(0.5) - rem(8.0)).max(100.0);
        let title_layout = env.layout_rich(&title_items, rem(5.0), 1.1, Some(title_text_w), false, true);
        let title_box_h = (rem(0.75) + title_layout.height).max(rem(8.0));

        // .character-tags: margin-top: -0.5rem; margin-left: 6rem; gap: 1rem;
        let tag_items: Vec<MeasuredTag> = ch
            .raw
            .tags
            .iter()
            .filter_map(|t| MeasuredTag::measure(env, TagKind::Character, t))
            .collect();
        let dims: Vec<(f32, f32)> = tag_items.iter().map(|t| (t.width, t.height)).collect();
        let mut tag_pos = vec![(0.0_f32, 0.0_f32); dims.len()];
        let tags_max_w = (info_w - rem(6.0)).max(80.0);
        let tags_height = layout_wrapped_tags(tags_max_w, rem(1.0), dims, |i, px, py| {
            tag_pos[i] = (px, py);
        });
        let tags: Vec<_> = tag_items
            .into_iter()
            .zip(tag_pos)
            .map(|(t, (px, py))| (t, px, py))
            .collect();

        // .info-divider: margin: 1rem 1.5rem 0; height: 4px
        // .info-story: margin: 1rem 2.5rem 0.75rem; font-size: 2.5rem; line-height: normal (~1.2)
        let story_layout = if env.options.display_story {
            ch.raw
                .story_text
                .as_deref()
                .filter(|s| !s.is_empty())
                .map(|story| {
                    let story_w = (info_w - rem(5.0)).max(100.0);
                    env.layout_text_normal_lh(
                        story,
                        rem(2.5),
                        hex_color("#9d918c"),
                        Some(story_w),
                        env.is_cjk(),
                        true,
                    )
                })
        } else {
            None
        };

        let first_skill = ch
            .parsed_skills
            .first()
            .map(|sk| MeasuredSkillBox::measure(env, sk, info_w));

        let mut info_content_h = rem(11.0)
            + title_box_h
            + rem(-0.5)
            + tags_height
            + rem(1.0)
            + 4.0
            + rem(1.0);
        if let Some(ref st) = story_layout {
            info_content_h += st.height + rem(0.75);
        } else {
            info_content_h += rem(0.75);
        }
        if let Some(ref fs) = first_skill {
            info_content_h += fs.height;
        }
        let header_height = card_cont_h.max(info_content_h);

        let gap = rem(2.0);
        let mut total_h = header_height;

        let mut other_skills = Vec::new();
        for sk in ch.parsed_skills.iter().skip(1) {
            let ms = MeasuredSkillBox::measure(env, sk, max_width);
            total_h += gap + ms.height;
            other_skills.push(ms);
        }

        let debug_box = if env.options.debug && !ch.debug_children.is_empty() {
            let db = MeasuredDebugBox::measure(env, &ch.debug_children, max_width);
            total_h += gap + db.height;
            Some(db)
        } else {
            None
        };

        let code_block = MeasuredCodeBlock::measure(env, ch.raw.id, max_width - rem(3.0));
        if let Some(ref cb) = code_block {
            total_h += gap + cb.height;
        }

        Self {
            character: ch.clone(),
            total_height: total_h,
            header_height,
            title_layout,
            title_box_h,
            tags,
            tags_height,
            story_layout,
            first_skill,
            other_skills,
            debug_box,
            code_block,
        }
    }

    pub fn paint(&self, env: &mut RenderEnv<'_>, canvas: &mut Canvas, x: f32, y: f32) {
        let card_cont_w = rem(38.0);
        let card_cont_h = rem(51.0);
        let info_x = x + card_cont_w;

        // 1. Left CardFace + HP + Energy bar
        let ch = &self.character;
        let cf_spec = CardFaceSpec {
            container_height: card_cont_h,
            card_face: Some(&ch.raw.card_face),
            card_face_url: ch.raw.card_face_url.as_deref(),
            name: &ch.raw.name,
            is_legend: false,
        };
        paint_card_face(env, canvas, x, y, &cf_spec, |env, canvas, local_tf, card_w, _card_h| {
            // .avatar-card-hp: left: 2rem, top: 0, transform: translate(-50%, -10%)
            if let Some(hp_pm) = env.get_local(AVATAR_CARD_HP) {
                let hp_w = rem(9.5); // ~108% of natural grid cell
                let hp_h = hp_w * (hp_pm.height() as f32 / hp_pm.width().max(1) as f32);
                let cx = rem(2.0);
                let cy = hp_h * 0.40;
                let img_x = cx - hp_w * 0.5 + rem(-0.1);
                let img_y = cy - hp_h * 0.5 + rem(-0.8);

                draw_drop_shadow(
                    canvas,
                    &hp_pm,
                    img_x,
                    img_y,
                    hp_w,
                    hp_h,
                    rem(0.4),
                    rem(0.35),
                    rem(0.2),
                    Color::from_rgba8(0, 0, 0, (0.2 * 255.0) as u8),
                    FitMode::Contain,
                    local_tf,
                );
                canvas.draw_pixmap_rect(
                    &hp_pm,
                    img_x,
                    img_y,
                    hp_w,
                    hp_h,
                    FitMode::Contain,
                    1.0,
                    local_tf,
                    None,
                );

                // Stroked HP number
                let buf_s = (hp_w * 1.4).ceil() as u32;
                let mut tmp = Canvas::new(buf_s, buf_s);
                let half = buf_s as f32 * 0.5;
                env.text.draw_stroked_text_centered(
                    &mut tmp,
                    &ch.raw.hp.to_string(),
                    rem(5.625),
                    half,
                    half,
                    Color::WHITE,
                    hex_color("#4c443a"),
                    10.0,
                );
                let paint = tiny_skia::PixmapPaint {
                    quality: tiny_skia::FilterQuality::Bilinear,
                    ..Default::default()
                };
                let tf = local_tf.pre_translate(cx - half, cy - half - rem(0.2));
                canvas
                    .pixmap
                    .draw_pixmap(0, 0, tmp.pixmap.as_ref(), &paint, tf, None);
            }

            // .energy-bar: right: 0.2rem, top: 5.5rem, transform: translateX(50%)
            let (energy_rel, energy_count) = special_energy(ch.raw.id)
                .map(|(p, c)| (p, c))
                .unwrap_or((AVATAR_CARD_ENERGY, ch.raw.max_energy.max(0) as usize));
            if energy_count > 0
                && let Some(en_pm) = env.get_local(energy_rel) {
                    let ew = rem(4.65);
                    let eh = ew * (en_pm.height() as f32 / en_pm.width().max(1) as f32);
                    let ex = card_w - rem(0.2) - ew * 0.5;
                    let mut ey = rem(5.5);
                    let gap_e = rem(0.1);
                    for _ in 0..energy_count {
                        draw_drop_shadow(
                            canvas,
                            &en_pm,
                            ex,
                            ey,
                            ew,
                            eh,
                            rem(0.3),
                            rem(0.15),
                            rem(0.4),
                            Color::from_rgba8(0, 0, 0, (0.67 * 255.0) as u8),
                            FitMode::Contain,
                            local_tf,
                        );
                        canvas.draw_pixmap_rect(
                            &en_pm,
                            ex,
                            ey,
                            ew,
                            eh,
                            FitMode::Contain,
                            1.0,
                            local_tf,
                            None,
                        );
                        ey += eh + gap_e;
                    }
                }
        });

        // 2. Right character-info
        let title_x = info_x + rem(0.5);
        let title_y = y + rem(11.0);
        if let Some(ti) = env.get_local(TITLE_ICON) {
            // background: center / contain no-repeat url(TitleIcon.png); background-position: 0 0rem;
            let tw = (self.title_box_h * (ti.width() as f32 / ti.height().max(1) as f32))
                .min(rem(60.0));
            canvas.draw_pixmap_rect(
                &ti,
                title_x,
                title_y,
                tw,
                self.title_box_h,
                FitMode::Contain,
                1.0,
                Transform::identity(),
                None,
            );
        }
        env.text.paint(
            canvas,
            &self.title_layout,
            title_x + rem(8.0),
            title_y + rem(0.75),
        );

        let tags_x = info_x + rem(6.0);
        let tags_y = title_y + self.title_box_h + rem(-0.5);
        for (t, px, py) in &self.tags {
            t.paint(env, canvas, tags_x + px, tags_y + py);
        }

        let divider_y = tags_y + self.tags_height + rem(1.0);
        let info_w = canvas.width() - rem(4.0) - info_x; // container inner width minus card_cont_w
        let _ = info_w;
        let right_edge = x + rem(38.0) + (1584.0 - rem(38.0));
        canvas.fill_rect(
            info_x + rem(1.5),
            divider_y,
            right_edge - info_x - rem(3.0),
            4.0,
            hex_color("#9d918c"),
        );

        let story_y = divider_y + 4.0 + rem(1.0);
        if let Some(ref st) = self.story_layout {
            env.text.paint(canvas, st, info_x + rem(2.5), story_y);
        }

        // First skill pushed to bottom of header via .spacer
        if let Some(ref fs) = self.first_skill {
            let fs_y = y + self.header_height - fs.height;
            fs.paint(env, canvas, info_x, fs_y);
        }

        // 3. Remaining skills, DebugBox, CodeBlock
        let gap = rem(2.0);
        let mut cur_y = y + self.header_height;
        for sk in &self.other_skills {
            cur_y += gap;
            sk.paint(env, canvas, x, cur_y);
            cur_y += sk.height;
        }
        if let Some(ref db) = self.debug_box {
            cur_y += gap;
            db.paint(env, canvas, x, cur_y);
            cur_y += db.height;
        }
        if let Some(ref cb) = self.code_block {
            cur_y += gap;
            cb.paint(env, canvas, x + rem(1.5), cur_y);
        }
    }
}
