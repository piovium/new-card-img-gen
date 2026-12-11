import {
  DATA_CODE_ANALYZER_RESULT_ENDPOINT,
  STATIC_DATA_API_ENDPOINT,
} from "./constants";
import type {
  AllRawData,
  CodeAnalyzerResult,
  Language,
  StaticDataMetadata,
} from "./types";

const dataCache = new Map<string, Promise<AllRawData>>();
let metadataPromise: Promise<StaticDataMetadata> | null = null;
let codeAnalyzerPromise: Promise<CodeAnalyzerResult[]> | null = null;

async function fetchJson<T>(url: string): Promise<T> {
  const resp = await fetch(url);
  if (!resp.ok) {
    throw new Error(`HTTP ${resp.status} (${url}): ${await resp.text()}`);
  }
  return (await resp.json()) as T;
}

export function getMetadata(): Promise<StaticDataMetadata> {
  if (!metadataPromise) {
    metadataPromise = fetchJson<StaticDataMetadata>(
      `${STATIC_DATA_API_ENDPOINT}/metadata`,
    ).catch((err) => {
      metadataPromise = null;
      throw err;
    });
  }
  return metadataPromise;
}

export function getData(version: string, language: Language): Promise<AllRawData> {
  const key = `${version}.${language}`;
  const existing = dataCache.get(key);
  if (existing) return existing;

  const task = Promise.all([
    fetchJson<{ data: AllRawData["characters"] }>(
      `${STATIC_DATA_API_ENDPOINT}/data/${version}/${language}/characters`,
    ),
    fetchJson<{ data: AllRawData["entities"] }>(
      `${STATIC_DATA_API_ENDPOINT}/data/${version}/${language}/entities`,
    ),
    fetchJson<{ data: AllRawData["keywords"] }>(
      `${STATIC_DATA_API_ENDPOINT}/data/${version}/${language}/keywords`,
    ),
  ])
    .then(([chars, ents, kws]) => ({
      characters: chars.data,
      entities: ents.data,
      keywords: kws.data,
    }))
    .catch((err) => {
      dataCache.delete(key);
      throw err;
    });

  dataCache.set(key, task);
  return task;
}

export function getCodeAnalyzerResults(): Promise<CodeAnalyzerResult[]> {
  if (!codeAnalyzerPromise) {
    codeAnalyzerPromise = fetchJson<unknown>(DATA_CODE_ANALYZER_RESULT_ENDPOINT)
      .then((raw) => {
        if (!Array.isArray(raw)) {
          throw new Error("代码分析端点返回的不是数组");
        }
        const seen = new Set<number>();
        const out: CodeAnalyzerResult[] = [];
        for (const item of raw) {
          if (typeof item !== "object" || item === null) continue;
          const rec = item as Record<string, unknown>;
          if (typeof rec.id !== "number" || seen.has(rec.id)) continue;
          seen.add(rec.id);
          out.push({
            id: rec.id,
            dependencies: Array.isArray(rec.dependencies)
              ? rec.dependencies.filter((d): d is number => typeof d === "number")
              : [],
            code: typeof rec.code === "string" ? rec.code : "",
          });
        }
        return out;
      })
      .catch((err) => {
        codeAnalyzerPromise = null;
        throw err;
      });
  }
  return codeAnalyzerPromise;
}
