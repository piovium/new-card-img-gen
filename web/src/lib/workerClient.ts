import { BASE_URL, STATIC_DATA_API_ENDPOINT } from "./constants";
import type { WorkerRequest, WorkerResponse } from "./renderWorker";
import type {
  AllRawData,
  CodeAnalyzerResult,
  Language,
  RenderFormat,
  WasmRenderOptionsPayload,
} from "./types";

export interface RenderedImageResult {
  blob: Blob;
  width: number;
  height: number;
  elapsedMs: number;
  format: RenderFormat;
}

type DistributiveOmit<T, K extends PropertyKey> = T extends unknown
  ? Omit<T, K>
  : never;

interface PendingCall {
  resolve: (resp: WorkerResponse) => void;
  reject: (err: Error) => void;
  onStatus?: (msg: string) => void;
}

let worker: Worker | null = null;
let initPromise: Promise<void> | null = null;
let nextId = 1;
const pending = new Map<number, PendingCall>();

function getWorker(): Worker {
  if (!worker) {
    worker = new Worker(new URL("./renderWorker.ts", import.meta.url), {
      type: "module",
    });
    worker.onmessage = (e: MessageEvent<WorkerResponse>) => {
      const resp = e.data;
      const call = pending.get(resp.id);
      if (!call) return;
      if (resp.type === "status") {
        call.onStatus?.(resp.message);
        return;
      }
      pending.delete(resp.id);
      if (resp.type === "error") {
        call.reject(new Error(resp.error));
      } else {
        call.resolve(resp);
      }
    };
    worker.onerror = (e) => {
      const err = new Error(e.message || "Web Worker 发生异常");
      for (const [, call] of pending) {
        call.reject(err);
      }
      pending.clear();
    };
  }
  return worker;
}

function callWorker(
  payload: DistributiveOmit<WorkerRequest, "id">,
  onStatus?: (msg: string) => void,
): Promise<WorkerResponse> {
  const id = nextId++;
  const w = getWorker();
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject, onStatus });
    w.postMessage({ ...payload, id } as WorkerRequest);
  });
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

export function initWorker(onStatus?: (msg: string) => void): Promise<void> {
  if (!initPromise) {
    initPromise = callWorker(
      {
        type: "init",
        baseUrl: BASE_URL,
        staticApiEndpoint: STATIC_DATA_API_ENDPOINT,
      },
      onStatus,
    )
      .then(() => undefined)
      .catch((err) => {
        initPromise = null;
        throw err;
      });
  }
  return initPromise;
}

export async function setWorkerBaseData(
  data: AllRawData,
  version: string,
  latestVersion: string,
  language: Language,
  onStatus?: (msg: string) => void,
): Promise<AllRawData> {
  await initWorker(onStatus);
  onStatus?.("写入并覆写卡牌数据...");
  const resp = await callWorker(
    {
      type: "setBaseData",
      dataJson: JSON.stringify(data),
      version,
      latestVersion,
      language,
    },
    onStatus,
  );
  if (resp.type !== "ok" || !resp.data) {
    throw new Error("setBaseData 返回格式异常");
  }
  return JSON.parse(resp.data) as AllRawData;
}

export async function setWorkerCodeResults(
  results: CodeAnalyzerResult[] | null,
): Promise<void> {
  await initWorker();
  await callWorker({
    type: "setCodeResults",
    resultsJson: results ? JSON.stringify(results) : null,
  });
}

export async function renderCardCached(
  options: WasmRenderOptionsPayload,
  newItemsRaw: AllRawData | null,
  onStatus?: (msg: string) => void,
): Promise<RenderedImageResult> {
  await initWorker(onStatus);
  const newItemsJson = newItemsRaw ? JSON.stringify(newItemsRaw) : null;
  const resp = await callWorker(
    {
      type: "render",
      options,
      newItemsJson,
    },
    onStatus,
  );
  if (resp.type !== "rendered") {
    throw new Error("render 返回格式异常");
  }
  return {
    blob: new Blob([resp.buffer], { type: mimeForFormat(resp.format) }),
    width: resp.width,
    height: resp.height,
    elapsedMs: resp.elapsedMs,
    format: resp.format,
  };
}

export async function renderCardDirect(
  data: AllRawData,
  options: WasmRenderOptionsPayload,
  codeAnalyzerResults?: CodeAnalyzerResult[],
): Promise<RenderedImageResult> {
  await initWorker();
  const resp = await callWorker({
    type: "renderDirect",
    inputJson: JSON.stringify({ data, options, codeAnalyzerResults }),
    format: options.renderFormat,
  });
  if (resp.type !== "rendered") {
    throw new Error("renderDirect 返回格式异常");
  }
  return {
    blob: new Blob([resp.buffer], { type: mimeForFormat(resp.format) }),
    width: resp.width,
    height: resp.height,
    elapsedMs: resp.elapsedMs,
    format: resp.format,
  };
}
