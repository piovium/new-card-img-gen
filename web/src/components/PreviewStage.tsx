import { createSignal, Show } from "solid-js";
import type { RenderFormat } from "../lib/types";
import type { RenderedImageResult } from "../lib/workerClient";
import { CheckIcon, CopyIcon, DownloadIcon } from "./Icons";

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
      if (typeof ClipboardItem !== "undefined" && navigator.clipboard?.write) {
        let pngBlob = res.blob;
        if (res.format !== "png") {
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
      alert("当前上下文不支持剪贴板写入图片，请直接点击导出");
    }
  };

  return (
    <section class="relative flex-1 h-full flex flex-col bg-stage overflow-hidden">
      {/* Floating Apple Capsule Toolbar */}
      <div class="pointer-events-none absolute top-3.5 left-4 right-4 z-20 flex justify-center">
        <div class="pointer-events-auto inline-flex flex-wrap items-center gap-2 px-3 py-1.5 rounded-full bg-white/85 backdrop-blur-xl border border-black/[0.08] shadow-[0_8px_28px_rgba(0,0,0,0.08),0_1px_3px_rgba(0,0,0,0.04)]">
          <Show
            when={props.result}
            fallback={
              <span class="px-1.5 text-[12px] text-label-secondary whitespace-nowrap">
                预览画布
              </span>
            }
          >
            {(res) => (
              <div class="flex items-center gap-1.5 px-1 text-[12px] text-label-secondary tabular-nums whitespace-nowrap">
                <span class="font-medium text-label">
                  {res().width} × {res().height}
                </span>
                <span class="text-label-tertiary">·</span>
                <span>{Math.round(res().elapsedMs)} ms</span>
                <span class="text-label-tertiary hidden xl:inline">·</span>
                <span class="hidden xl:inline">
                  {(res().blob.size / 1024).toFixed(0)} KB
                </span>
              </div>
            )}
          </Show>

          <div class="hidden sm:block h-4 w-px bg-black/[0.1]" />

          {/* Zoom pill */}
          <div class="hidden sm:flex items-center text-[12px] whitespace-nowrap">
            <button
              type="button"
              onClick={() => stepZoom(-0.15)}
              class="w-6 h-6 rounded-full hover:bg-black/[0.06] text-label-secondary flex items-center justify-center transition cursor-pointer"
              title="缩小"
            >
              −
            </button>
            <button
              type="button"
              onClick={toggleFit}
              class="px-2 h-6 rounded-full hover:bg-black/[0.06] font-medium text-label min-w-[3rem] text-center transition cursor-pointer"
              title="切换适应窗口 / 100%"
            >
              {zoomLabel()}
            </button>
            <button
              type="button"
              onClick={() => stepZoom(0.15)}
              class="w-6 h-6 rounded-full hover:bg-black/[0.06] text-label-secondary flex items-center justify-center transition cursor-pointer"
              title="放大"
            >
              +
            </button>
          </div>

          <div class="h-4 w-px bg-black/[0.1]" />

          {/* Format selector + optional JPEG quality */}
          <div class="flex items-center gap-1.5 px-1">
            <select
              aria-label="输出格式"
              value={props.format}
              disabled={props.loading}
              onChange={(e) =>
                props.onFormatChange(e.currentTarget.value as RenderFormat)
              }
              class="text-[12px] font-medium bg-transparent text-label focus:outline-none cursor-pointer"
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
                class="w-14 accent-apple-blue cursor-pointer"
              />
            </Show>
          </div>

          <button
            type="button"
            disabled={!props.result || props.loading}
            onClick={handleCopy}
            class="inline-flex items-center gap-1 px-2.5 py-1 rounded-full hover:bg-black/[0.06] text-[12px] font-medium text-label disabled:opacity-40 disabled:pointer-events-none transition cursor-pointer whitespace-nowrap"
          >
            <Show
              when={copied()}
              fallback={
                <>
                  <CopyIcon class="w-3.5 h-3.5 text-label-secondary" />
                  <span>复制</span>
                </>
              }
            >
              <CheckIcon class="w-3.5 h-3.5 text-apple-green" />
              <span class="text-[#248a3d]">已复制</span>
            </Show>
          </button>

          <button
            type="button"
            disabled={!props.result || props.loading}
            onClick={props.onDownload}
            class="inline-flex items-center gap-1 px-3 py-1 rounded-full bg-apple-blue hover:bg-apple-blue-hover text-white text-[12px] font-medium shadow-xs disabled:opacity-40 disabled:pointer-events-none transition cursor-pointer whitespace-nowrap"
          >
            <DownloadIcon class="w-3.5 h-3.5" />
            <span>导出</span>
          </button>
        </div>
      </div>

      {/* Main Scrollable Stage */}
      <div class="relative flex-1 overflow-auto thin-scroll px-5 md:px-8 pt-16 pb-8 flex items-start justify-center">
        <Show when={props.error}>
          {(err) => (
            <div
              role="alert"
              class="max-w-md w-full rounded-[14px] border border-apple-red/20 bg-white px-4 py-3.5 text-[13px] text-label shadow-sm mt-12"
            >
              <div class="font-semibold text-apple-red mb-1">渲染失败</div>
              <div class="text-[12px] font-mono text-label-secondary break-all">
                {err()}
              </div>
            </div>
          )}
        </Show>

        <Show
          when={props.previewUrl && !props.error}
          fallback={
            <Show when={!props.error}>
              <div class="flex flex-col items-center justify-center gap-3 py-32 text-label-secondary">
                <div class="w-7 h-7 rounded-full border-2 border-black/[0.1] border-t-apple-blue animate-spin" />
                <div class="text-[13px] font-medium text-label">
                  {props.statusText || "正在准备渲染引擎..."}
                </div>
                <div class="text-[12px] text-label-tertiary">
                  首次加载字体后将自动缓存在本地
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
                  : {
                      width: `${1712 * (zoomMode() as number)}px`,
                      "max-width": "none",
                    }
              }
              class={`block rounded-[4px] shadow-[0_18px_50px_rgba(0,0,0,0.14),0_2px_10px_rgba(0,0,0,0.06)] ring-1 ring-black/[0.06] select-none cursor-zoom-in transition-opacity duration-150 ${
                zoomMode() === "fit" ? "w-full max-w-[856px] h-auto" : "h-auto"
              } ${props.loading ? "opacity-65" : "opacity-100"}`}
            />
          </div>
        </Show>

        {/* Quiet Apple floating HUD — strictly hidden when idle */}
        <Show when={props.loading && props.previewUrl}>
          <div
            data-testid="render-status-pill"
            class="fixed bottom-4 right-5 z-30 inline-flex items-center gap-2 px-3 py-1.5 rounded-full bg-white/90 backdrop-blur-xl border border-black/[0.08] text-label text-[12px] font-medium shadow-[0_6px_20px_rgba(0,0,0,0.1)]"
          >
            <span class="w-3 h-3 rounded-full border-[1.5px] border-black/15 border-t-apple-blue animate-spin" />
            <span>{props.statusText || "渲染中..."}</span>
          </div>
        </Show>
      </div>
    </section>
  );
};
