import { createSignal, Show } from "solid-js";
import type { RenderFormat } from "../lib/types";
import type { RenderedImageResult } from "../lib/workerClient";
import { CheckIcon, CopyIcon, DownloadIcon, SparklesIcon } from "./Icons";

interface PreviewStageProps {
  previewUrl: string | undefined;
  result: RenderedImageResult | undefined;
  loading: boolean;
  statusText: string | undefined;
  error: string | undefined;
  format: RenderFormat;
  quality: number;
  onFormatChange: (fmt: RenderFormat) => void;
  onQualityChange: (q: number) => void;
  onDownload: () => void;
}

export const PreviewStage = (props: PreviewStageProps) => {
  const [zoomMode, setZoomMode] = createSignal<"fit" | number>("fit");
  const [copied, setCopied] = createSignal(false);

  const zoomLabel = () => {
    const z = zoomMode();
    return z === "fit" ? "适应" : `${Math.round(z * 100)}%`;
  };

  const stepZoom = (delta: number) => {
    const current = zoomMode() === "fit" ? 0.5 : (zoomMode() as number);
    const next = Math.min(1.5, Math.max(0.25, Number((current + delta).toFixed(2))));
    setZoomMode(next);
  };

  const toggleFit = () => {
    setZoomMode((z) => (z === "fit" ? 1 : "fit"));
  };

  const handleCopy = async () => {
    const res = props.result;
    if (!res) return;
    try {
      if (
        typeof ClipboardItem !== "undefined" &&
        navigator.clipboard?.write
      ) {
        let pngBlob = res.blob;
        if (res.format !== "png") {
          // Draw onto offscreen canvas to convert to PNG for clipboard compatibility
          const bmp = await createImageBitmap(res.blob);
          const canvas = document.createElement("canvas");
          canvas.width = bmp.width;
          canvas.height = bmp.height;
          const ctx = canvas.getContext("2d");
          ctx?.drawImage(bmp, 0, 0);
          bmp.close();
          pngBlob = await new Promise<Blob>((resolve, reject) =>
            canvas.toBlob(
              (b) => (b ? resolve(b) : reject(new Error("Canvas export failed"))),
              "image/png",
            ),
          );
        }
        await navigator.clipboard.write([
          new ClipboardItem({ "image/png": pngBlob }),
        ]);
        setCopied(true);
        setTimeout(() => setCopied(false), 1800);
      }
    } catch (err) {
      console.warn("复制图片失败:", err);
      alert("当前浏览器上下文不支持剪贴板写入图片，请直接点击下载");
    }
  };

  return (
    <section class="relative flex-1 h-full flex flex-col studio-grid-bg overflow-hidden">
      {/* Top Preview Toolbar */}
      <div class="shrink-0 flex flex-wrap items-center justify-between gap-2 px-4 py-2.5 border-b border-border/80 bg-panel/85 backdrop-blur-sm">
        <div class="flex items-center gap-2 text-xs text-ink-muted whitespace-nowrap">
          <Show
            when={props.result}
            fallback={<span>预览画布</span>}
          >
            {(res) => (
              <div class="flex items-center gap-2 tabular-nums">
                <span class="px-2 py-0.5 rounded-md bg-panel-subtle border border-border font-mono text-ink">
                  {res().width} × {res().height}
                </span>
                <span class="px-2 py-0.5 rounded-md bg-emerald-50 border border-emerald-200 text-emerald-800 font-medium">
                  WASM {Math.round(res().elapsedMs)} ms
                </span>
                <span class="text-ink-faint hidden xl:inline">
                  {(res().blob.size / 1024).toFixed(0)} KB
                </span>
              </div>
            )}
          </Show>
        </div>

        <div class="flex items-center gap-2 shrink-0">
          {/* Zoom group */}
          <div class="hidden sm:flex items-center rounded-lg border border-border bg-panel p-0.5 text-xs">
            <button
              type="button"
              onClick={() => stepZoom(-0.15)}
              class="px-2 py-1 rounded hover:bg-panel-subtle text-ink-muted"
              title="缩小"
            >
              -
            </button>
            <button
              type="button"
              onClick={toggleFit}
              class="px-2 py-1 rounded hover:bg-panel-subtle font-medium text-ink min-w-[3.2rem] text-center"
              title="切换适应窗口 / 100%"
            >
              {zoomLabel()}
            </button>
            <button
              type="button"
              onClick={() => stepZoom(0.15)}
              class="px-2 py-1 rounded hover:bg-panel-subtle text-ink-muted"
              title="放大"
            >
              +
            </button>
          </div>

          {/* Format + Quality */}
          <div class="flex items-center gap-1.5 rounded-lg border border-border bg-panel px-2 py-1">
            <select
              aria-label="输出格式"
              value={props.format}
              disabled={props.loading}
              onChange={(e) =>
                props.onFormatChange(e.currentTarget.value as RenderFormat)
              }
              class="text-xs font-medium bg-transparent text-ink focus:outline-none cursor-pointer"
            >
              <option value="png">PNG</option>
              <option value="jpeg">JPEG</option>
              <option value="webp">WebP</option>
            </select>
            <Show when={props.format === "jpeg"}>
              <input
                type="range"
                min="0.5"
                max="1"
                step="0.05"
                value={props.quality}
                onInput={(e) =>
                  props.onQualityChange(Number(e.currentTarget.value))
                }
                title={`质量 ${Math.round(props.quality * 100)}%`}
                class="w-14 accent-accent cursor-pointer"
              />
            </Show>
          </div>

          <button
            type="button"
            disabled={!props.result || props.loading}
            onClick={handleCopy}
            class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-lg border border-border bg-panel hover:bg-panel-subtle text-xs font-medium text-ink disabled:opacity-45 disabled:pointer-events-none transition cursor-pointer whitespace-nowrap"
          >
            <Show
              when={copied()}
              fallback={
                <>
                  <CopyIcon class="w-3.5 h-3.5" />
                  <span>复制</span>
                </>
              }
            >
              <CheckIcon class="w-3.5 h-3.5 text-emerald-600" />
              <span class="text-emerald-700">已复制</span>
            </Show>
          </button>

          <button
            type="button"
            disabled={!props.result || props.loading}
            onClick={props.onDownload}
            class="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-lg bg-accent hover:bg-accent-hover text-white text-xs font-medium shadow-xs disabled:opacity-45 disabled:pointer-events-none transition cursor-pointer whitespace-nowrap"
          >
            <DownloadIcon class="w-3.5 h-3.5" />
            <span>导出图片</span>
          </button>
        </div>
      </div>

      {/* Main Scrollable Stage */}
      <div class="relative flex-1 overflow-auto thin-scroll p-4 md:p-6 flex items-start justify-center">
        <Show when={props.error}>
          {(err) => (
            <div
              role="alert"
              class="max-w-lg w-full rounded-xl border border-red-200 bg-red-50 px-4 py-3 text-sm text-red-800 shadow-sm mt-8"
            >
              <div class="font-semibold mb-1">渲染失败</div>
              <div class="text-xs font-mono break-all">{err()}</div>
            </div>
          )}
        </Show>

        <Show
          when={props.previewUrl && !props.error}
          fallback={
            <Show when={!props.error}>
              <div class="flex flex-col items-center justify-center gap-3 py-28 text-ink-muted">
                <div class="w-10 h-10 rounded-full border-2 border-accent/30 border-t-accent animate-spin" />
                <div class="text-sm font-medium">
                  {props.statusText || "正在准备 Rust WASM 渲染引擎..."}
                </div>
                <div class="text-xs text-ink-faint">
                  首次加载字体 (HYWH / MSYH) 后将由浏览器自动缓存
                </div>
              </div>
            </Show>
          }
        >
          <div class="flex justify-center w-full">
            <img
              src={props.previewUrl}
              alt="卡图预览"
              onClick={toggleFit}
              title="点击切换适应窗口 / 100% 原尺寸"
              style={
                zoomMode() === "fit"
                  ? undefined
                  : { width: `${1712 * (zoomMode() as number)}px`, "max-width": "none" }
              }
              class={`block rounded shadow-xl ring-1 ring-black/10 select-none cursor-zoom-in transition-opacity duration-150 ${
                zoomMode() === "fit" ? "w-full max-w-[856px] h-auto" : "h-auto"
              } ${props.loading ? "opacity-65" : "opacity-100"}`}
            />
          </div>
        </Show>

        {/* Non-blocking live worker status pill */}
        <Show when={props.loading && props.previewUrl}>
          <div class="fixed bottom-4 right-5 z-30 inline-flex items-center gap-2 px-3 py-1.5 rounded-full bg-ink text-white text-xs shadow-lg">
            <SparklesIcon class="w-3.5 h-3.5 text-amber-300 animate-pulse" />
            <span>{props.statusText || "Rust WASM 渲染中..."}</span>
          </div>
        </Show>
      </div>
    </section>
  );
};
