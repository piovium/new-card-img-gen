use crate::constants::{
    adjustment_subject_label, description_icon_image, dice_image_path, special_energy,
    tag_image_path, AVATAR_CARD_ENERGY, AVATAR_CARD_HP, CARD_LEGEND_FRAME, CARD_NORMAL_FRAME,
    DEFAULT_LOGO, FIGURE_DECOR, HEADER_DECOR, HEADER_DECOR_ONECARD, KEYWORD_CARDBACK_BOTTOM,
    KEYWORD_CARDBACK_REPEAT, KEYWORD_CARD_FRAME, NEW_SIGN_CHS, NEW_SIGN_EN, OLD_SIGN_CHS,
    OLD_SIGN_EN, PAGE_TITLE_ICON, READONLY_MARK, TITLE_ICON,
};
use crate::model::{AllRawData, ImageSource};
#[cfg(feature = "native")]
use crate::model::{CodeAnalyzerResult, Language, StaticDataMetadata};
#[cfg(feature = "native")]
use crate::overrides::{apply_overrides, resolve_override_version};
use base64::Engine;
#[cfg(feature = "native")]
use futures::future::join_all;
#[cfg(feature = "native")]
use moka::future::Cache;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
#[cfg(feature = "native")]
use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(feature = "native")]
use std::time::Duration;
use thiserror::Error;
use tiny_skia::Pixmap;

#[derive(Debug, Error)]
pub enum AssetError {
    #[cfg(feature = "native")]
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[cfg(feature = "native")]
    #[error("HTTP {status} from {url}: {body}")]
    HttpStatus {
        url: String,
        status: reqwest::StatusCode,
        body: String,
    },
    #[cfg(feature = "native")]
    #[error("IO error reading {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("Image decode failed for {key}: {msg}")]
    ImageDecode { key: String, msg: String },
    #[error("JSON parse failed: {0}")]
    Json(#[from] serde_json::Error),
}

#[cfg(feature = "native")]
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CategoryWrapper<T> {
    data: Vec<T>,
}

#[cfg(feature = "native")]
#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct AssetsManagerOptionsEnv {
    api_base_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ImageKey {
    Local(String),
    RemoteRaw(String),
    RemoteUrl(String),
    Placeholder { w: u32, h: u32 },
}

impl From<&ImageSource> for ImageKey {
    fn from(src: &ImageSource) -> Self {
        match src {
            ImageSource::LocalAsset(p) => ImageKey::Local(p.clone()),
            ImageSource::RemoteRaw(n) => ImageKey::RemoteRaw(n.clone()),
            ImageSource::RemoteUrl(u) => ImageKey::RemoteUrl(u.clone()),
            ImageSource::Placeholder { w, h, .. } => ImageKey::Placeholder { w: *w, h: *h },
        }
    }
}

pub type ImageMap = HashMap<ImageKey, Arc<Pixmap>>;

#[cfg(feature = "native")]
pub struct AssetStore {
    client: reqwest::Client,
    static_api_base: String,
    code_analyzer_endpoint: String,
    assets_dir: PathBuf,
    metadata_cache: Cache<(), Arc<StaticDataMetadata>>,
    data_cache: Cache<(String, Language), Arc<AllRawData>>,
    code_cache: Cache<(), Arc<Vec<CodeAnalyzerResult>>>,
    image_cache: Cache<ImageKey, Arc<Pixmap>>,
}

#[cfg(feature = "native")]
impl AssetStore {
    pub fn from_env() -> Self {
        let opts_raw = std::env::var("ASSETS_MANAGER_OPTIONS").unwrap_or_default();
        let opts: AssetsManagerOptionsEnv = if opts_raw.trim().is_empty() {
            AssetsManagerOptionsEnv::default()
        } else {
            serde_json::from_str(&opts_raw).unwrap_or_default()
        };

        let static_api_base = std::env::var("STATIC_DATA_API_BASE_URL")
            .ok()
            .filter(|s| !s.is_empty())
            .or(opts.api_base_url)
            .unwrap_or_else(|| "https://static-data.piovium.org".to_string());
        let static_api_base = static_api_base.trim_end_matches('/').to_string();

        let code_analyzer_endpoint = std::env::var("DATA_CODE_ANALYZER_RESULT_ENDPOINT")
            .ok()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "https://play.piovium.org/api/data_code_analyzer_result".to_string());

        let assets_dir = std::env::var("ASSETS_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("public"));

        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("card-img-gen-rust/0.1")
            .build()
            .expect("failed to build reqwest client");

        Self {
            client,
            static_api_base,
            code_analyzer_endpoint,
            assets_dir,
            metadata_cache: Cache::builder()
                .time_to_live(Duration::from_secs(300))
                .max_capacity(4)
                .build(),
            data_cache: Cache::builder()
                .time_to_live(Duration::from_secs(1800))
                .max_capacity(16)
                .build(),
            code_cache: Cache::builder()
                .time_to_live(Duration::from_secs(600))
                .max_capacity(2)
                .build(),
            image_cache: Cache::builder()
                .max_capacity(512)
                .build(),
        }
    }

    pub fn assets_dir(&self) -> &Path {
        &self.assets_dir
    }

    fn api_v5(&self) -> String {
        format!("{}/api/v5", self.static_api_base)
    }

    pub async fn get_metadata(&self) -> Result<Arc<StaticDataMetadata>, AssetError> {
        if let Some(m) = self.metadata_cache.get(&()).await {
            return Ok(m);
        }
        let url = format!("{}/metadata", self.api_v5());
        let resp = self.client.get(&url).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(AssetError::HttpStatus { url, status, body });
        }
        let meta: StaticDataMetadata = resp.json().await?;
        let arc = Arc::new(meta);
        self.metadata_cache.insert((), arc.clone()).await;
        Ok(arc)
    }

    async fn fetch_category<T: serde::de::DeserializeOwned>(
        &self,
        version: &str,
        lang: Language,
        category: &str,
    ) -> Result<Vec<T>, AssetError> {
        let url = format!(
            "{}/data/{}/{}/{}",
            self.api_v5(),
            version,
            lang.as_str(),
            category
        );
        let resp = self.client.get(&url).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(AssetError::HttpStatus { url, status, body });
        }
        let wrapper: CategoryWrapper<T> = resp.json().await?;
        Ok(wrapper.data)
    }

    pub async fn get_data(
        &self,
        version: &str,
        lang: Language,
    ) -> Result<Arc<AllRawData>, AssetError> {
        let key = (version.to_string(), lang);
        if let Some(cached) = self.data_cache.get(&key).await {
            return Ok(cached);
        }

        let meta = self.get_metadata().await?;
        let (chars_res, ents_res, kws_res) = tokio::join!(
            self.fetch_category(version, lang, "characters"),
            self.fetch_category(version, lang, "entities"),
            self.fetch_category(version, lang, "keywords"),
        );

        let mut data = AllRawData {
            characters: chars_res?,
            entities: ents_res?,
            keywords: kws_res?,
        };
        let resolved_ver = resolve_override_version(version, &meta.latest_version);
        apply_overrides(&mut data, &resolved_ver, lang);

        let arc = Arc::new(data);
        self.data_cache.insert(key, arc.clone()).await;
        Ok(arc)
    }

    pub async fn get_code_analyzer_results(
        &self,
    ) -> Result<Arc<Vec<CodeAnalyzerResult>>, AssetError> {
        if let Some(cached) = self.code_cache.get(&()).await {
            return Ok(cached);
        }
        let url = self.code_analyzer_endpoint.clone();
        let resp = self.client.get(&url).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(AssetError::HttpStatus { url, status, body });
        }
        let val: serde_json::Value = resp.json().await?;
        let arr = val.as_array().ok_or_else(|| AssetError::ImageDecode {
            key: url.clone(),
            msg: "code analyzer endpoint did not return an array".to_string(),
        })?;
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::with_capacity(arr.len());
        for item in arr {
            if let Ok(parsed) = serde_json::from_value::<CodeAnalyzerResult>(item.clone())
                && seen.insert(parsed.id) {
                    out.push(parsed);
                }
        }
        let arc = Arc::new(out);
        self.code_cache.insert((), arc.clone()).await;
        Ok(arc)
    }

    pub async fn get_image(&self, key: &ImageKey) -> Result<Arc<Pixmap>, AssetError> {
        if let Some(pm) = self.image_cache.get(key).await {
            return Ok(pm);
        }

        let pm = match key {
            ImageKey::Local(rel) => {
                let rel_clean = rel.trim_start_matches('/');
                let full_path = self.assets_dir.join(rel_clean);
                let bytes = tokio::fs::read(&full_path).await.map_err(|e| AssetError::Io {
                    path: full_path.display().to_string(),
                    source: e,
                })?;
                decode_image_bytes(&bytes, rel_clean)?
            }
            ImageKey::RemoteRaw(name) => {
                let url = format!("{}/image/raw/{}", self.api_v5(), name);
                self.fetch_and_decode_url(&url).await?
            }
            ImageKey::RemoteUrl(url) => {
                if let Some(data_rest) = url.strip_prefix("data:") {
                    decode_data_uri(data_rest, url)?
                } else if url.starts_with('/') || url.starts_with("./") {
                    let rel_clean = url.trim_start_matches("./").trim_start_matches('/');
                    let full_path = self.assets_dir.join(rel_clean);
                    let bytes =
                        tokio::fs::read(&full_path).await.map_err(|e| AssetError::Io {
                            path: full_path.display().to_string(),
                            source: e,
                        })?;
                    decode_image_bytes(&bytes, rel_clean)?
                } else {
                    self.fetch_and_decode_url(url).await?
                }
            }
            ImageKey::Placeholder { w, h } => {
                let mut pm = Pixmap::new((*w).max(1), (*h).max(1)).unwrap();
                pm.fill(tiny_skia::Color::from_rgba8(203, 192, 166, 255));
                pm
            }
        };

        let arc = Arc::new(pm);
        self.image_cache.insert(key.clone(), arc.clone()).await;
        Ok(arc)
    }

#[cfg(feature = "native")]
    async fn fetch_and_decode_url(&self, url: &str) -> Result<Pixmap, AssetError> {
        let resp = self.client.get(url).send().await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            return Err(AssetError::HttpStatus {
                url: url.to_string(),
                status,
                body,
            });
        }
        let bytes = resp.bytes().await?;
        decode_image_bytes(&bytes, url)
    }

    pub async fn prefetch_images(&self, keys: Vec<ImageKey>) -> ImageMap {
        let unique: Vec<ImageKey> = keys
            .into_iter()
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        let futs = unique.into_iter().map(|k| async move {
            let res = self.get_image(&k).await;
            (k, res)
        });
        let results = join_all(futs).await;
        let mut map = HashMap::new();
        for (k, res) in results {
            match res {
                Ok(pm) => {
                    map.insert(k, pm);
                }
                Err(e) => {
                    tracing::warn!(?k, error = %e, "failed to load image asset");
                }
            }
        }
        map
    }
}

pub fn decode_data_uri(rest: &str, full: &str) -> Result<Pixmap, AssetError> {
    let Some((meta, data)) = rest.split_once(',') else {
        return Err(AssetError::ImageDecode {
            key: full.to_string(),
            msg: "invalid data URI".to_string(),
        });
    };
    let bytes = if meta.ends_with(";base64") {
        base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(|e| AssetError::ImageDecode {
                key: full.to_string(),
                msg: e.to_string(),
            })?
    } else {
        data.as_bytes().to_vec()
    };
    decode_image_bytes(&bytes, full)
}

pub fn decode_image_bytes(bytes: &[u8], key: &str) -> Result<Pixmap, AssetError> {
    let trimmed = bytes.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(0);
    let head = &bytes[trimmed..];
    if (head.starts_with(b"<svg") || head.starts_with(b"<?xml") || key.ends_with(".svg"))
        && let Ok(pm) = decode_svg_bytes(bytes, 256) {
            return Ok(pm);
        }

    let dyn_img = image::load_from_memory(bytes).map_err(|e| AssetError::ImageDecode {
        key: key.to_string(),
        msg: e.to_string(),
    })?;
    let rgba = dyn_img.to_rgba8();
    Ok(rgba_to_pixmap(&rgba))
}

fn decode_svg_bytes(bytes: &[u8], target_height: u32) -> Result<Pixmap, String> {
    let opt = resvg::usvg::Options::default();
    let resolvers = resvg::usvg::Resolvers::default();
    let tree = resvg::usvg::Tree::from_data(bytes, &opt, &resolvers).map_err(|e| e.to_string())?;
    let size = tree.size();
    let w0 = size.width().max(1.0);
    let h0 = size.height().max(1.0);
    let scale = if h0 < target_height as f32 {
        target_height as f32 / h0
    } else {
        1.0
    };
    let pw = (w0 * scale).round().max(1.0) as u32;
    let ph = (h0 * scale).round().max(1.0) as u32;
    let mut pixmap = Pixmap::new(pw, ph).ok_or_else(|| "pixmap alloc failed".to_string())?;
    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(pixmap)
}

pub fn rgba_to_pixmap(rgba: &image::RgbaImage) -> Pixmap {
    let (w, h) = rgba.dimensions();
    let mut pm = Pixmap::new(w.max(1), h.max(1)).expect("pixmap alloc");
    let src = rgba.as_raw();
    let dst = pm.data_mut();
    for (s, d) in src.as_chunks::<4>().0.iter().zip(dst.chunks_exact_mut(4)) {
        let a = s[3] as u32;
        if a == 0 {
            d[0] = 0;
            d[1] = 0;
            d[2] = 0;
            d[3] = 0;
        } else if a == 255 {
            d[0] = s[0];
            d[1] = s[1];
            d[2] = s[2];
            d[3] = 255;
        } else {
            d[0] = ((s[0] as u32 * a + 127) / 255) as u8;
            d[1] = ((s[1] as u32 * a + 127) / 255) as u8;
            d[2] = ((s[2] as u32 * a + 127) / 255) as u8;
            d[3] = a as u8;
        }
    }
    pm
}

fn add_desc_keys(keys: &mut Vec<ImageKey>, tokens: &[crate::model::DescriptionToken]) {
    for t in tokens {
        if let crate::model::DescriptionToken::Icon { id, .. } = t
            && let Some(def) = description_icon_image(*id) {
                match def {
                    crate::constants::DescriptionIconDef::Image(p) => {
                        keys.push(ImageKey::Local(p.to_string()));
                    }
                    crate::constants::DescriptionIconDef::TagIcon(tag) => {
                        if let Some(p) = tag_image_path(tag) {
                            keys.push(ImageKey::Local(p));
                        }
                    }
                }
            }
    }
}

fn add_cost_keys(keys: &mut Vec<ImageKey>, costs: &[crate::model::PlayCost]) {
    for c in costs {
        if let Some(p) = dice_image_path(&c.cost_type) {
            keys.push(ImageKey::Local(p));
        }
    }
}

fn add_child_keys(keys: &mut Vec<ImageKey>, child: &crate::model::ParsedChild) {
    use crate::constants::{card_face_source, icon_source};
    use crate::model::ParsedChild;
    match child {
        ParsedChild::Skill(s) => {
            let src = icon_source(
                None,
                s.raw.icon.as_deref(),
                None,
                s.raw.icon_url.as_deref(),
                Some(&s.raw.skill_type),
                &s.raw.name,
            );
            keys.push((&src).into());
            add_cost_keys(keys, &s.raw.play_cost);
            add_desc_keys(keys, &s.parsed_description);
        }
        ParsedChild::Entity(e) => {
            if e.raw.card_face.as_deref().is_some_and(|s| !s.is_empty())
                || e.raw.card_face_url.as_deref().is_some_and(|s| !s.is_empty())
            {
                let cf = card_face_source(
                    e.raw.card_face.as_deref(),
                    e.raw.card_face_url.as_deref(),
                    &e.raw.name,
                );
                keys.push((&cf).into());
            } else {
                let src = icon_source(
                    e.raw.buff_icon.as_deref(),
                    None,
                    e.raw.buff_icon_url.as_deref(),
                    None,
                    Some(&e.raw.entity_type),
                    &e.raw.name,
                );
                keys.push((&src).into());
            }
            if let Some(p) = tag_image_path(&e.raw.entity_type) {
                keys.push(ImageKey::Local(p));
            }
            for tag in &e.raw.tags {
                if let Some(p) = tag_image_path(tag) {
                    keys.push(ImageKey::Local(p));
                }
            }
            add_cost_keys(keys, &e.raw.play_cost);
            add_desc_keys(keys, &e.parsed_description);
        }
        ParsedChild::Keyword(k) => {
            add_desc_keys(keys, &k.parsed_description);
        }
    }
}

/// Collects all image keys needed for a render job so they can be fetched in parallel before rendering.
pub fn collect_required_image_keys(
    options: &crate::model::RenderOptions,
    character: Option<&crate::model::ParsedCharacter>,
    action_cards: &[crate::model::ParsedActionCard],
    data: &AllRawData,
) -> Vec<ImageKey> {
    use crate::constants::{card_face_source, icon_source};

    let mut keys = vec![
        ImageKey::Local(HEADER_DECOR.to_string()),
        ImageKey::Local(HEADER_DECOR_ONECARD.to_string()),
        ImageKey::Local(TITLE_ICON.to_string()),
        ImageKey::Local(FIGURE_DECOR.to_string()),
        ImageKey::Local(CARD_NORMAL_FRAME.to_string()),
        ImageKey::Local(CARD_LEGEND_FRAME.to_string()),
        ImageKey::Local(KEYWORD_CARD_FRAME.to_string()),
        ImageKey::Local(KEYWORD_CARDBACK_REPEAT.to_string()),
        ImageKey::Local(KEYWORD_CARDBACK_BOTTOM.to_string()),
        ImageKey::Local(PAGE_TITLE_ICON.to_string()),
        ImageKey::Local(READONLY_MARK.to_string()),
        ImageKey::Local(AVATAR_CARD_HP.to_string()),
        ImageKey::Local(AVATAR_CARD_ENERGY.to_string()),
        ImageKey::Local(NEW_SIGN_CHS.to_string()),
        ImageKey::Local(NEW_SIGN_EN.to_string()),
        ImageKey::Local(OLD_SIGN_CHS.to_string()),
        ImageKey::Local(OLD_SIGN_EN.to_string()),
        ImageKey::Local(format!("assets/cardbacks/{}.png", options.cardback_image)),
    ];

    if let Some(url) = options.author_image_url.as_deref().filter(|s| !s.is_empty()) {
        keys.push(ImageKey::RemoteUrl(url.to_string()));
    } else {
        keys.push(ImageKey::Local(DEFAULT_LOGO.to_string()));
    }

    if let Some(ch) = character {
        let cf = card_face_source(
            Some(&ch.raw.card_face),
            ch.raw.card_face_url.as_deref(),
            &ch.raw.name,
        );
        keys.push((&cf).into());
        if let Some((sp_path, _)) = special_energy(ch.raw.id) {
            keys.push(ImageKey::Local(sp_path.to_string()));
        }
        for tag in &ch.raw.tags {
            if let Some(p) = tag_image_path(tag) {
                keys.push(ImageKey::Local(p));
            }
        }
        for sk in &ch.parsed_skills {
            let src = icon_source(
                None,
                sk.raw.icon.as_deref(),
                None,
                sk.raw.icon_url.as_deref(),
                Some(&sk.raw.skill_type),
                &sk.raw.name,
            );
            keys.push((&src).into());
            add_cost_keys(&mut keys, &sk.raw.play_cost);
            add_desc_keys(&mut keys, &sk.parsed_description);
            for child in &sk.children {
                add_child_keys(&mut keys, child);
            }
        }
        for child in &ch.debug_children {
            add_child_keys(&mut keys, child);
        }
    }

    for ac in action_cards {
        let cf = card_face_source(
            ac.raw.card_face.as_deref(),
            ac.raw.card_face_url.as_deref(),
            &ac.raw.name,
        );
        keys.push((&cf).into());
        if let Some(p) = tag_image_path(&ac.raw.entity_type) {
            keys.push(ImageKey::Local(p));
        }
        for tag in &ac.raw.tags {
            if let Some(p) = tag_image_path(tag) {
                keys.push(ImageKey::Local(p));
            }
        }
        if let Some(si) = ac.raw.shown_icon.as_deref()
            && let Some(p) = tag_image_path(si) {
                keys.push(ImageKey::Local(p));
            }
        add_cost_keys(&mut keys, &ac.raw.play_cost);
        if let Some(p) = dice_image_path("GCG_COST_DICE_SAME") {
            keys.push(ImageKey::Local(p));
        }
        add_desc_keys(&mut keys, &ac.parsed_description);
        for child in &ac.children {
            add_child_keys(&mut keys, child);
        }
        for child in &ac.debug_children {
            add_child_keys(&mut keys, child);
        }
    }

    // Balance adjustment card faces & inline sprite icons
    for adj in &options.adjustments {
        if let Some(parsed_id) = adj.id.as_i64() {
            if let Some(ch) = data.characters.iter().find(|c| c.id == parsed_id) {
                let cf = card_face_source(
                    Some(&ch.card_face),
                    ch.card_face_url.as_deref(),
                    &ch.name,
                );
                keys.push((&cf).into());
            } else if let Some(ent) = data.entities.iter().find(|e| e.id == parsed_id)
                && let Some(cf_name) = ent.card_face.as_deref().filter(|s| !s.is_empty()) {
                    keys.push(ImageKey::RemoteRaw(cf_name.to_string()));
                }
        }
        for rec in &adj.adjustment {
            let _ = adjustment_subject_label(options.language, &rec.subject);
            for raw in [&rec.old_data, &rec.new_data] {
                let mut rest = raw.as_str();
                while let Some(idx) = rest.find("{SPRITE_PRESET#") {
                    rest = &rest[idx + 15..];
                    if let Some(end) = rest.find('}')
                        && let Ok(id) = rest[..end].parse::<i64>()
                            && let Some(def) = description_icon_image(id) {
                                match def {
                                    crate::constants::DescriptionIconDef::Image(p) => {
                                        keys.push(ImageKey::Local(p.to_string()));
                                    }
                                    crate::constants::DescriptionIconDef::TagIcon(t) => {
                                        if let Some(p) = tag_image_path(t) {
                                            keys.push(ImageKey::Local(p));
                                        }
                                    }
                                }
                            }
                }
            }
        }
    }

    keys
}
