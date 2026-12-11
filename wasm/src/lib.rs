use card_img_gen::assets::{
    collect_required_image_keys, decode_data_uri, decode_image_bytes, ImageKey, ImageMap,
};
use card_img_gen::gfx::FontRegistry;
use card_img_gen::model::{
    AdjustmentData, AllRawData, CodeAnalyzerResult, Language, RenderFormat, RenderMode,
    RenderOptions,
};
use card_img_gen::overrides::{apply_overrides, resolve_override_version};
use card_img_gen::renderer::{encode_pixmap, prepare_render_data, render_to_pixmap};
use serde::Deserialize;
use std::borrow::Cow;
use std::collections::HashSet;
use std::sync::Arc;
use tiny_skia::Pixmap;
use wasm_bindgen::prelude::*;

fn js_err(msg: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&msg.to_string())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WasmRenderOptions {
    mode: RenderMode,
    #[serde(default)]
    character_id: i64,
    #[serde(default)]
    action_card_id: i64,
    #[serde(default)]
    language: Language,
    #[serde(default = "default_version")]
    version: String,
    #[serde(default = "default_cardback")]
    cardback_image: String,
    author_name: Option<String>,
    author_image_url: Option<String>,
    #[serde(default = "default_true")]
    display_id: bool,
    #[serde(default = "default_true")]
    display_story: bool,
    #[serde(default)]
    mirrored_layout: bool,
    #[serde(default)]
    debug: bool,
    #[serde(default)]
    render_format: RenderFormat,
    #[serde(default = "default_quality")]
    render_quality: f32,
    watermark_text: Option<String>,
    #[serde(default)]
    include_talent: bool,
    versioned_action_card_selection: Option<Vec<bool>>,
    #[serde(default)]
    adjustments: Vec<AdjustmentData>,
}

fn default_version() -> String {
    "latest".to_string()
}

fn default_cardback() -> String {
    "UI_Gcg_CardBack_Championship_11".to_string()
}

fn default_true() -> bool {
    true
}

fn default_quality() -> f32 {
    1.0
}

impl From<WasmRenderOptions> for RenderOptions {
    fn from(o: WasmRenderOptions) -> Self {
        RenderOptions {
            mode: o.mode,
            character_id: o.character_id,
            action_card_id: o.action_card_id,
            language: o.language,
            version: o.version,
            cardback_image: o.cardback_image,
            author_name: o.author_name.filter(|s| !s.is_empty()),
            author_image_url: o.author_image_url.filter(|s| !s.is_empty()),
            display_id: o.display_id,
            display_story: o.display_story,
            mirrored_layout: o.mirrored_layout,
            debug: o.debug,
            format: o.render_format,
            quality: o.render_quality,
            watermark_text: o.watermark_text.filter(|s| !s.trim().is_empty()),
            include_talent: o.include_talent,
            versioned_action_card_selection: o.versioned_action_card_selection,
            adjustments: o.adjustments,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WasmRenderInput {
    data: AllRawData,
    options: WasmRenderOptions,
    code_analyzer_results: Option<Vec<CodeAnalyzerResult>>,
}

#[wasm_bindgen]
pub struct RenderOutput {
    bytes: Vec<u8>,
    width: u32,
    height: u32,
}

#[wasm_bindgen]
impl RenderOutput {
    #[wasm_bindgen(getter)]
    pub fn bytes(&self) -> Vec<u8> {
        self.bytes.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn width(&self) -> u32 {
        self.width
    }

    #[wasm_bindgen(getter)]
    pub fn height(&self) -> u32 {
        self.height
    }
}

#[wasm_bindgen]
pub struct WasmRenderer {
    fonts: FontRegistry,
    images: ImageMap,
    base_data: Option<AllRawData>,
    code_results: Option<Vec<CodeAnalyzerResult>>,
}

impl Default for WasmRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl WasmRenderer {
    fn resolve_data(&self, new_items_json: Option<&str>) -> Result<Cow<'_, AllRawData>, JsValue> {
        let base = self
            .base_data
            .as_ref()
            .ok_or_else(|| js_err("base_data has not been loaded"))?;
        let Some(raw) = new_items_json.map(str::trim).filter(|s| !s.is_empty()) else {
            return Ok(Cow::Borrowed(base));
        };
        let extra: AllRawData = serde_json::from_str(raw).map_err(js_err)?;
        if extra.characters.is_empty() && extra.entities.is_empty() && extra.keywords.is_empty() {
            return Ok(Cow::Borrowed(base));
        }
        let mut merged = base.clone();
        merged.characters.extend(extra.characters);
        merged.entities.extend(extra.entities);
        merged.keywords.extend(extra.keywords);
        Ok(Cow::Owned(merged))
    }

    fn collect_missing(&mut self, keys: Vec<ImageKey>) -> Result<String, JsValue> {
        let mut seen = HashSet::new();
        let mut missing = Vec::new();

        for key in keys {
            if !seen.insert(key.clone()) || self.images.contains_key(&key) {
                continue;
            }
            match &key {
                ImageKey::Placeholder { w, h } => {
                    let mut pm = Pixmap::new((*w).max(1), (*h).max(1))
                        .ok_or_else(|| js_err("placeholder pixmap alloc failed"))?;
                    pm.fill(tiny_skia::Color::from_rgba8(203, 192, 166, 255));
                    self.images.insert(key, Arc::new(pm));
                }
                ImageKey::RemoteUrl(url) if url.starts_with("data:") => {
                    if let Some(rest) = url.strip_prefix("data:")
                        && let Ok(pm) = decode_data_uri(rest, url)
                    {
                        self.images.insert(key, Arc::new(pm));
                    }
                }
                _ => {
                    missing.push(key);
                }
            }
        }

        serde_json::to_string(&missing).map_err(js_err)
    }
}

#[wasm_bindgen]
impl WasmRenderer {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        console_error_panic_hook::set_once();
        Self {
            fonts: FontRegistry::new_empty(),
            images: ImageMap::new(),
            base_data: None,
            code_results: None,
        }
    }

    pub fn register_font(&mut self, family: &str, bytes: &[u8]) {
        let static_family: &'static str = match family {
            "HYWH" => "HYWH",
            "MSYH" => "MSYH",
            _ => Box::leak(family.to_string().into_boxed_str()),
        };
        self.fonts.register_font(static_family, bytes.to_vec());
    }

    pub fn set_base_data(
        &mut self,
        data_json: &str,
        version: &str,
        latest_version: &str,
        language: &str,
    ) -> Result<String, JsValue> {
        let mut data: AllRawData = serde_json::from_str(data_json).map_err(js_err)?;
        let lang = match language.to_uppercase().as_str() {
            "EN" => Language::EN,
            _ => Language::CHS,
        };
        let resolved = resolve_override_version(version, latest_version);
        apply_overrides(&mut data, &resolved, lang);
        let out_json = serde_json::to_string(&data).map_err(js_err)?;
        self.base_data = Some(data);
        Ok(out_json)
    }

    pub fn set_code_analyzer_results(&mut self, results_json: &str) -> Result<(), JsValue> {
        let results: Vec<CodeAnalyzerResult> = serde_json::from_str(results_json).map_err(js_err)?;
        self.code_results = Some(results);
        Ok(())
    }

    pub fn clear_code_analyzer_results(&mut self) {
        self.code_results = None;
    }

    pub fn apply_overrides_json(
        &self,
        data_json: &str,
        version: &str,
        latest_version: &str,
        language: &str,
    ) -> Result<String, JsValue> {
        let mut data: AllRawData = serde_json::from_str(data_json).map_err(js_err)?;
        let lang = match language.to_uppercase().as_str() {
            "EN" => Language::EN,
            _ => Language::CHS,
        };
        let resolved = resolve_override_version(version, latest_version);
        apply_overrides(&mut data, &resolved, lang);
        serde_json::to_string(&data).map_err(js_err)
    }

    pub fn list_missing_images_cached(
        &mut self,
        options_json: &str,
        new_items_json: Option<String>,
    ) -> Result<String, JsValue> {
        let wasm_opts: WasmRenderOptions = serde_json::from_str(options_json).map_err(js_err)?;
        let options: RenderOptions = wasm_opts.into();
        let data = self.resolve_data(new_items_json.as_deref())?;
        let prepared = prepare_render_data(&data, &options);
        let keys = collect_required_image_keys(
            &options,
            prepared.character.as_ref(),
            &prepared.action_cards,
            &data,
        );
        self.collect_missing(keys)
    }

    pub fn render_cached(
        &self,
        options_json: &str,
        new_items_json: Option<String>,
    ) -> Result<RenderOutput, JsValue> {
        let wasm_opts: WasmRenderOptions = serde_json::from_str(options_json).map_err(js_err)?;
        let options: RenderOptions = wasm_opts.into();
        let data = self.resolve_data(new_items_json.as_deref())?;
        let prepared = prepare_render_data(&data, &options);
        let pixmap = render_to_pixmap(
            &data,
            &options,
            &prepared,
            &self.images,
            self.code_results.as_deref(),
            &self.fonts,
        );
        let width = pixmap.width();
        let height = pixmap.height();
        let bytes = encode_pixmap(&pixmap, options.format, options.quality).map_err(js_err)?;
        Ok(RenderOutput {
            bytes,
            width,
            height,
        })
    }

    pub fn list_missing_images(&mut self, input_json: &str) -> Result<String, JsValue> {
        let input: WasmRenderInput = serde_json::from_str(input_json).map_err(js_err)?;
        let options: RenderOptions = input.options.into();
        let prepared = prepare_render_data(&input.data, &options);
        let keys = collect_required_image_keys(
            &options,
            prepared.character.as_ref(),
            &prepared.action_cards,
            &input.data,
        );
        self.collect_missing(keys)
    }

    pub fn put_image(&mut self, key_json: &str, bytes: &[u8]) -> Result<(), JsValue> {
        let key: ImageKey = serde_json::from_str(key_json).map_err(js_err)?;
        let label = format!("{key:?}");
        let pm = decode_image_bytes(bytes, &label).map_err(js_err)?;
        self.images.insert(key, Arc::new(pm));
        Ok(())
    }

    pub fn render(&self, input_json: &str) -> Result<RenderOutput, JsValue> {
        let input: WasmRenderInput = serde_json::from_str(input_json).map_err(js_err)?;
        let options: RenderOptions = input.options.into();
        let prepared = prepare_render_data(&input.data, &options);
        let pixmap = render_to_pixmap(
            &input.data,
            &options,
            &prepared,
            &self.images,
            input.code_analyzer_results.as_deref(),
            &self.fonts,
        );
        let width = pixmap.width();
        let height = pixmap.height();
        let bytes = encode_pixmap(&pixmap, options.format, options.quality).map_err(js_err)?;
        Ok(RenderOutput {
            bytes,
            width,
            height,
        })
    }
}
