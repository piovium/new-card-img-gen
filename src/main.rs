mod assets;
mod constants;
mod gfx;
mod highlight;
mod model;
mod overrides;
mod parser;
mod renderer;
mod server;

use assets::AssetStore;
use clap::{Parser, Subcommand};
use gfx::FontRegistry;
use model::{Language, RenderFormat, RenderMode, RenderOptions};
use server::{execute_render, run_server, AppState};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Semaphore;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "card-img-gen", version, about = "Pure Rust GI-TCG card image generator")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Start the HTTP rendering server (default)
    Serve {
        #[arg(long)]
        port: Option<u16>,
    },
    /// Render a single card image directly to a file
    Render {
        #[arg(long)]
        id: i64,
        #[arg(long, default_value = "CHS")]
        lang: String,
        #[arg(long, default_value = "latest")]
        version: String,
        #[arg(long, default_value = "out.png")]
        out: PathBuf,
        #[arg(long, default_value = "png")]
        format: String,
        #[arg(long, default_value = "UI_Gcg_CardBack_Championship_11")]
        cardback: String,
        #[arg(long)]
        author_name: Option<String>,
        #[arg(long)]
        author_image_url: Option<String>,
        #[arg(long, default_value_t = true)]
        display_id: bool,
        #[arg(long, default_value_t = true)]
        display_story: bool,
        #[arg(long, default_value_t = false)]
        debug: bool,
        #[arg(long, default_value_t = false)]
        mirrored: bool,
        #[arg(long)]
        watermark: Option<String>,
    },
}

fn make_state() -> AppState {
    let assets = Arc::new(AssetStore::from_env());
    let fonts = Arc::new(FontRegistry::load_from_assets_dir(assets.assets_dir()));
    let concurrency = std::env::var("RENDER_CONCURRENCY")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .unwrap_or(4);
    AppState {
        assets,
        fonts,
        render_sem: Arc::new(Semaphore::new(concurrency)),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let cli = Cli::parse();
    let state = make_state();

    match cli.command {
        None => {
            let port = std::env::var("PORT")
                .ok()
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(3000);
            run_server(state, port).await?;
        }
        Some(Command::Serve { port }) => {
            let port = port.unwrap_or_else(|| {
                std::env::var("PORT")
                    .ok()
                    .and_then(|s| s.parse::<u16>().ok())
                    .unwrap_or(3000)
            });
            run_server(state, port).await?;
        }
        Some(Command::Render {
            id,
            lang,
            version,
            out,
            format,
            cardback,
            author_name,
            author_image_url,
            display_id,
            display_story,
            debug,
            mirrored,
            watermark,
        }) => {
            let language = match lang.to_uppercase().as_str() {
                "EN" => Language::EN,
                _ => Language::CHS,
            };
            let render_format = match format.to_lowercase().as_str() {
                "jpeg" | "jpg" => RenderFormat::Jpeg,
                "webp" => RenderFormat::Webp,
                _ => RenderFormat::Png,
            };
            let mode = if id > 100000 {
                RenderMode::SingleActionCard
            } else {
                RenderMode::Character
            };
            let options = RenderOptions {
                mode,
                character_id: id,
                action_card_id: id,
                language,
                version,
                cardback_image: cardback,
                author_name,
                author_image_url,
                display_id,
                display_story,
                mirrored_layout: mirrored,
                debug,
                format: render_format,
                quality: 1.0,
                watermark_text: watermark,
                include_talent: false,
                versioned_action_card_selection: None,
                adjustments: Vec::new(),
            };

            let t0 = Instant::now();
            let (bytes, warnings, w, h) = execute_render(&state, options).await?;
            std::fs::write(&out, &bytes)?;
            println!(
                "Rendered {}x{} ({:.1} KB) in {:.1}ms -> {} (warnings: {:?})",
                w,
                h,
                bytes.len() as f64 / 1024.0,
                t0.elapsed().as_secs_f64() * 1000.0,
                out.display(),
                warnings
            );
        }
    }
    Ok(())
}
