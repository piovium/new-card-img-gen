use crate::assets::{collect_required_image_keys, AssetStore};
use crate::gfx::FontRegistry;
use crate::model::{RenderOptions, RenderRequest};
use crate::renderer::{encode_pixmap, prepare_render_data, render_to_pixmap};
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct AppState {
    pub assets: Arc<AssetStore>,
    pub fonts: Arc<FontRegistry>,
    pub render_sem: Arc<Semaphore>,
}

#[derive(Serialize)]
struct ErrorResponse {
    success: bool,
    error: String,
}

#[derive(Serialize)]
struct RenderResponse {
    success: bool,
    warnings: Vec<String>,
    url: String,
}

fn json_error(msg: impl Into<String>) -> Response {
    (
        StatusCode::OK,
        Json(ErrorResponse {
            success: false,
            error: msg.into(),
        }),
    )
        .into_response()
}

pub async fn execute_render(
    state: &AppState,
    options: RenderOptions,
) -> Result<(Vec<u8>, Vec<String>, u32, u32), String> {
    let mut warnings = Vec::new();
    let code_results = if options.debug {
        match state.assets.get_code_analyzer_results().await {
            Ok(res) => Some(res),
            Err(e) => {
                tracing::error!(error = %e, "code analyzer fetch failed");
                warnings.push(format!("实现代码加载失败，已跳过 Code 区块：{e}"));
                None
            }
        }
    } else {
        None
    };

    let data = state
        .assets
        .get_data(&options.version, options.language)
        .await
        .map_err(|e| e.to_string())?;

    let prepared = prepare_render_data(&data, &options);
    let keys = collect_required_image_keys(
        &options,
        prepared.character.as_ref(),
        &prepared.action_cards,
        &data,
    );
    let images = state.assets.prefetch_images(keys).await;

    let _permit = state
        .render_sem
        .acquire()
        .await
        .map_err(|e| e.to_string())?;

    let fonts = state.fonts.clone();
    let format = options.format;
    let quality = options.quality;

    let (bytes, w, h) = tokio::task::spawn_blocking(move || {
        let pm = render_to_pixmap(
            &data,
            &options,
            &prepared,
            &images,
            code_results.as_deref().map(|v| v.as_slice()),
            &fonts,
        );
        let w = pm.width();
        let h = pm.height();
        let bytes = encode_pixmap(&pm, format, quality)?;
        Ok::<_, String>((bytes, w, h))
    })
    .await
    .map_err(|e| e.to_string())??;

    Ok((bytes, warnings, w, h))
}

async fn health() -> &'static str {
    "ok"
}

async fn render_handler(
    State(state): State<AppState>,
    payload: Result<Json<RenderRequest>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Json(req) = match payload {
        Ok(j) => j,
        Err(e) => return json_error(e.to_string()),
    };
    let options = match req.into_options() {
        Ok(o) => o,
        Err(e) => return json_error(e),
    };
    let mime = options.format.mime_type();
    match execute_render(&state, options).await {
        Ok((bytes, warnings, _w, _h)) => {
            let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
            Json(RenderResponse {
                success: true,
                warnings,
                url: format!("data:{mime};base64,{b64}"),
            })
            .into_response()
        }
        Err(e) => json_error(e),
    }
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/render", post(render_handler))
        .with_state(state)
}

pub async fn run_server(state: AppState, port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let app = build_router(state);
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "HTTP render server listening");
    axum::serve(listener, app).await?;
    Ok(())
}
