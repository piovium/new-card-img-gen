import init, { WasmRenderer } from "../wasm/card_img_gen_wasm";
import type { RenderFormat, WasmRenderOptionsPayload } from "./types";

type ImageKey =
  | { Local: string }
  | { RemoteRaw: string }
  | { RemoteUrl: string }
  | { Placeholder: { w: number; h: number } };

export type WorkerRequest =
  | {
      id: number;
      type: "init";
      baseUrl: string;
      staticApiEndpoint: string;
    }
  | {
      id: number;
      type: "setBaseData";
      dataJson: string;
      version: string;
      latestVersion: string;
      language: string;
    }
  | {
      id: number;
      type: "setCodeResults";
      resultsJson: string | null;
    }
  | {
      id: number;
      type: "render";
      options: WasmRenderOptionsPayload;
      newItemsJson: string | null;
    }
  | {
      id: number;
      type: "renderDirect";
      inputJson: string;
      format: RenderFormat;
    };

export type WorkerResponse =
  | { id: number; type: "status"; message: string }
  | { id: number; type: "ok"; data?: string }
  | {
      id: number;
      type: "rendered";
      buffer: ArrayBuffer;
      width: number;
      height: number;
      elapsedMs: number;
      format: RenderFormat;
    }
  | { id: number; type: "error"; error: string };

const FONT_CACHE_NAME = "card-img-gen-fonts-v1";
let renderer: WasmRenderer | null = null;
let workerBaseUrl = "/";
let workerApiEndpoint = "https://static-data.piovium.org/api/v5";
const failedImageKeys = new Set<string>();

function resolveAssetUrl(relPath: string): string {
  const clean = relPath.replace(/^\/+/, "");
  const base = workerBaseUrl.endsWith("/")
    ? workerBaseUrl
    : `${workerBaseUrl}/`;
  return `${base}${clean}`;
}

function keyToFetchUrl(key: ImageKey): string | null {
  if ("Local" in key) return resolveAssetUrl(key.Local);
  if ("RemoteRaw" in key) {
    return `${workerApiEndpoint}/image/raw/${key.RemoteRaw}`;
  }
  if ("RemoteUrl" in key) return key.RemoteUrl;
  return null;
}

async function fetchFontCached(relPath: string): Promise<ArrayBuffer> {
  const url = resolveAssetUrl(relPath);
  try {
    if ("caches" in self) {
      const cache = await caches.open(FONT_CACHE_NAME);
      const hit = await cache.match(url);
      if (hit) {
        return await hit.arrayBuffer();
      }
      const resp = await fetch(url);
      if (!resp.ok) throw new Error(`加载字体失败 (${url}): HTTP ${resp.status}`);
      await cache.put(url, resp.clone());
      return await resp.arrayBuffer();
    }
  } catch {
    // Fallback to regular fetch if Cache API is unavailable
  }
  const resp = await fetch(url);
  if (!resp.ok) throw new Error(`加载字体失败 (${url}): HTTP ${resp.status}`);
  return await resp.arrayBuffer();
}

async function prefetchMissingKeys(
  id: number,
  missingJson: string,
  r: WasmRenderer,
) {
  const missingKeys = JSON.parse(missingJson) as ImageKey[];
  const toFetch = missingKeys.filter(
    (k) => !failedImageKeys.has(JSON.stringify(k)),
  );
  if (toFetch.length === 0) return;

  self.postMessage({
    id,
    type: "status",
    message: `加载素材 (${toFetch.length})...`,
  } satisfies WorkerResponse);

  await Promise.all(
    toFetch.map(async (key) => {
      const keyStr = JSON.stringify(key);
      const url = keyToFetchUrl(key);
      if (!url) return;
      try {
        const resp = await fetch(url);
        if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
        const buf = await resp.arrayBuffer();
        r.put_image(keyStr, new Uint8Array(buf));
      } catch (err) {
        console.warn(`[worker] 跳过素材加载 (${url}):`, err);
        failedImageKeys.add(keyStr);
      }
    }),
  );
}

self.onmessage = async (event: MessageEvent<WorkerRequest>) => {
  const req = event.data;
  try {
    if (req.type === "init") {
      workerBaseUrl = req.baseUrl;
      workerApiEndpoint = req.staticApiEndpoint;
      if (!renderer) {
        self.postMessage({
          id: req.id,
          type: "status",
          message: "初始化 WASM 引擎...",
        } satisfies WorkerResponse);
        await init();
        const instance = new WasmRenderer();

        self.postMessage({
          id: req.id,
          type: "status",
          message: "加载字体 (HYWH / MSYH)...",
        } satisfies WorkerResponse);
        const [hywhBuf, msyhBuf] = await Promise.all([
          fetchFontCached("assets/font/HYWH.ttf"),
          fetchFontCached("assets/font/msyh.ttc"),
        ]);
        instance.register_font("HYWH", new Uint8Array(hywhBuf));
        instance.register_font("MSYH", new Uint8Array(msyhBuf));
        renderer = instance;
      }
      self.postMessage({ id: req.id, type: "ok" } satisfies WorkerResponse);
      return;
    }

    if (!renderer) {
      throw new Error("WasmRenderer 尚未初始化");
    }

    if (req.type === "setBaseData") {
      const patched = renderer.set_base_data(
        req.dataJson,
        req.version,
        req.latestVersion,
        req.language,
      );
      self.postMessage({
        id: req.id,
        type: "ok",
        data: patched,
      } satisfies WorkerResponse);
      return;
    }

    if (req.type === "setCodeResults") {
      if (req.resultsJson) {
        renderer.set_code_analyzer_results(req.resultsJson);
      } else {
        renderer.clear_code_analyzer_results();
      }
      self.postMessage({ id: req.id, type: "ok" } satisfies WorkerResponse);
      return;
    }

    if (req.type === "render") {
      const optsJson = JSON.stringify(req.options);
      const missingJson = renderer.list_missing_images_cached(
        optsJson,
        req.newItemsJson ?? undefined,
      );
      await prefetchMissingKeys(req.id, missingJson, renderer);

      self.postMessage({
        id: req.id,
        type: "status",
        message: "Rust WASM 渲染中...",
      } satisfies WorkerResponse);

      const t0 = performance.now();
      const out = renderer.render_cached(
        optsJson,
        req.newItemsJson ?? undefined,
      );
      try {
        const elapsedMs = performance.now() - t0;
        const copy = new Uint8Array(out.bytes);
        const buffer = copy.buffer;
        const msg: WorkerResponse = {
          id: req.id,
          type: "rendered",
          buffer,
          width: out.width,
          height: out.height,
          elapsedMs,
          format: req.options.renderFormat,
        };
        (self as unknown as Worker).postMessage(msg, [buffer]);
      } finally {
        out.free();
      }
      return;
    }

    if (req.type === "renderDirect") {
      const missingJson = renderer.list_missing_images(req.inputJson);
      await prefetchMissingKeys(req.id, missingJson, renderer);
      const t0 = performance.now();
      const out = renderer.render(req.inputJson);
      try {
        const elapsedMs = performance.now() - t0;
        const copy = new Uint8Array(out.bytes);
        const buffer = copy.buffer;
        const msg: WorkerResponse = {
          id: req.id,
          type: "rendered",
          buffer,
          width: out.width,
          height: out.height,
          elapsedMs,
          format: req.format,
        };
        (self as unknown as Worker).postMessage(msg, [buffer]);
      } finally {
        out.free();
      }
    }
  } catch (err) {
    self.postMessage({
      id: req.id,
      type: "error",
      error: err instanceof Error ? err.message : String(err),
    } satisfies WorkerResponse);
  }
};
