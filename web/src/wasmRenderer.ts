import type { CodeAnalyzerResult } from "./codeAnalyzer";
import { BASE_URL } from "./constants";
import { STATIC_DATA_API_ENDPOINT } from "./shared";
import type { AllRawData, AppConfig, Language } from "./types";
import init, { WasmRenderer } from "./wasm/card_img_gen_wasm";

export type RenderFormat = "png" | "jpeg" | "webp";

export interface WasmRenderInput {
  data: AllRawData;
  options: Omit<AppConfig, "data" | "codeAnalyzerResults"> & {
    renderFormat: RenderFormat;
    renderQuality: number;
  };
  codeAnalyzerResults?: CodeAnalyzerResult[];
}

export interface WasmRenderResult {
  blob: Blob;
  width: number;
  height: number;
  elapsedMs: number;
  format: RenderFormat;
}

type WasmImageKey =
  | { Local: string }
  | { RemoteRaw: string }
  | { RemoteUrl: string }
  | { Placeholder: { w: number; h: number } };

let rendererPromise: Promise<WasmRenderer> | null = null;
const failedImageKeys = new Set<string>();

function resolveAssetUrl(relPath: string): string {
  const clean = relPath.replace(/^\/+/, "");
  const base = BASE_URL.endsWith("/") ? BASE_URL : `${BASE_URL}/`;
  return `${base}${clean}`;
}

function keyToFetchUrl(key: WasmImageKey): string | null {
  if ("Local" in key) {
    return resolveAssetUrl(key.Local);
  }
  if ("RemoteRaw" in key) {
    return `${STATIC_DATA_API_ENDPOINT}/image/raw/${key.RemoteRaw}`;
  }
  if ("RemoteUrl" in key) {
    return key.RemoteUrl;
  }
  return null;
}

function mimeForFormat(format: RenderFormat): string {
  switch (format) {
    case "jpeg":
      return "image/jpeg";
    case "webp":
      return "image/webp";
    default:
      return "image/png";
  }
}

export async function ensureWasmRenderer(
  onStatus?: (msg: string) => void,
): Promise<WasmRenderer> {
  if (!rendererPromise) {
    rendererPromise = (async () => {
      onStatus?.("初始化 WASM 渲染引擎...");
      await init();
      const renderer = new WasmRenderer();

      onStatus?.("加载字体中 (HYWH / MSYH)...");
      const [hywhBuf, msyhBuf] = await Promise.all([
        fetch(resolveAssetUrl("assets/font/HYWH.ttf")).then((r) => {
          if (!r.ok) throw new Error(`加载 HYWH.ttf 失败: HTTP ${r.status}`);
          return r.arrayBuffer();
        }),
        fetch(resolveAssetUrl("assets/font/msyh.ttc")).then((r) => {
          if (!r.ok) throw new Error(`加载 msyh.ttc 失败: HTTP ${r.status}`);
          return r.arrayBuffer();
        }),
      ]);

      renderer.register_font("HYWH", new Uint8Array(hywhBuf));
      renderer.register_font("MSYH", new Uint8Array(msyhBuf));
      return renderer;
    })().catch((err) => {
      rendererPromise = null;
      throw err;
    });
  }
  return rendererPromise;
}

export async function applyOverridesWithWasm(
  data: AllRawData,
  version: string,
  latestVersion: string,
  language: Language,
  onStatus?: (msg: string) => void,
): Promise<AllRawData> {
  const renderer = await ensureWasmRenderer(onStatus);
  const patchedJson = renderer.apply_overrides_json(
    JSON.stringify(data),
    version,
    latestVersion,
    language,
  );
  return JSON.parse(patchedJson) as AllRawData;
}

export async function renderCardWithWasm(
  input: WasmRenderInput,
  onStatus?: (msg: string) => void,
): Promise<WasmRenderResult> {
  const renderer = await ensureWasmRenderer(onStatus);
  const inputJson = JSON.stringify(input);

  const missingJson = renderer.list_missing_images(inputJson);
  const missingKeys = JSON.parse(missingJson) as WasmImageKey[];
  const toFetch = missingKeys.filter(
    (k) => !failedImageKeys.has(JSON.stringify(k)),
  );

  if (toFetch.length > 0) {
    onStatus?.(`加载素材 (${toFetch.length})...`);
    await Promise.all(
      toFetch.map(async (key) => {
        const keyStr = JSON.stringify(key);
        const url = keyToFetchUrl(key);
        if (!url) return;
        try {
          const resp = await fetch(url);
          if (!resp.ok) {
            throw new Error(`HTTP ${resp.status}`);
          }
          const buf = await resp.arrayBuffer();
          renderer.put_image(keyStr, new Uint8Array(buf));
        } catch (err) {
          console.warn(`跳过素材加载 (${url}):`, err);
          failedImageKeys.add(keyStr);
        }
      }),
    );
  }

  onStatus?.("Rust WASM 渲染中...");
  await new Promise<void>((resolve) =>
    requestAnimationFrame(() => setTimeout(resolve, 0)),
  );

  const t0 = performance.now();
  const output = renderer.render(inputJson);
  try {
    const elapsedMs = performance.now() - t0;
    const width = output.width;
    const height = output.height;
    const bytes = new Uint8Array(output.bytes);
    const blob = new Blob([bytes], {
      type: mimeForFormat(input.options.renderFormat),
    });
    return {
      blob,
      width,
      height,
      elapsedMs,
      format: input.options.renderFormat,
    };
  } finally {
    output.free();
  }
}
