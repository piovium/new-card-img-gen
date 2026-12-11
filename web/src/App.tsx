import { makePersisted } from "@solid-primitives/storage";
import * as R from "remeda";
import {
  createEffect,
  createMemo,
  createResource,
  createSignal,
  onCleanup,
  onMount,
  Show,
} from "solid-js";
import "./App.css";
import {
  indexCodeAnalyzerResults,
  type CodeAnalyzerResult,
} from "./codeAnalyzer";
import { Forms, type FormValue } from "./components/form/Forms";
import { BASE_URL } from "./constants";
import { GlobalSettings } from "./context";
import { getNewItemData } from "./formData";
import {
  MOCK_NEW_CHARACTERS,
  MOCK_NEW_ENTITIES,
  MOCK_NEW_KEYWORDS,
} from "./mockData";
import { getCodeAnalyzerResults, getData, getMetadata } from "./shared";
import {
  type AllRawData,
  type AppConfig,
  type RenderAppOption,
  type Version,
  VERSION_REGEX,
} from "./types";
import {
  applyOverridesWithWasm,
  ensureWasmRenderer,
  renderCardWithWasm,
  type RenderFormat,
} from "./wasmRenderer";

const EMPTY_DATA: AllRawData = {
  keywords: [],
  characters: [],
  entities: [],
};

const search = new URLSearchParams(window.location.search);

let versionFromUrl = search.get("version") || undefined;
if (versionFromUrl && !VERSION_REGEX.test(versionFromUrl)) {
  alert(
    "URL 中的 version 参数格式错误，应为 vX.Y.Z（可带版本后缀）、latest 或 beta",
  );
  versionFromUrl = "latest";
}

const INITIAL_NEW_ITEMS: FormValue["newItems"] = {
  characters: MOCK_NEW_CHARACTERS,
  entities: MOCK_NEW_ENTITIES,
  keywords: MOCK_NEW_KEYWORDS,
};

const INITIAL_FORM_VALUE: FormValue = {
  general: {
    mode: "character",
    characterId: 1503,
    actionCardId: 332005,
    language: "CHS",
    version: "latest",
    authorName: "❤︎ From「雨酱牌」",
    authorImageUrl: `${BASE_URL}vite.svg`,
    cardbackImage: "UI_Gcg_CardBack_NodKrai",
    displayId: true,
    displayStory: true,
    mirroredLayout: false,
    watermarkText: "",
    debug: false,
    includeTalent: false,
  },
  newItems: INITIAL_NEW_ITEMS,
  adjustments: [],
  versionedActionCardSelection: [],
};

const removeUndefined = <T extends Record<string, unknown>>(obj: T): T => {
  return Object.fromEntries(
    Object.entries(obj).filter(([, v]) => typeof v !== "undefined"),
  ) as T;
};

const formValueFromUrl = {
  general: removeUndefined({
    characterId: Number(search.get("character_id") || Number.NaN) || void 0,
    actionCardId: Number(search.get("action_card_id") || Number.NaN) || void 0,
    version: (versionFromUrl as Version) || void 0,
  }),
  newItems: INITIAL_NEW_ITEMS,
  versionedActionCardSelection: [] as boolean[],
} as const;

const [persistedFormValue, setPersistedFormValue] = makePersisted(
  // eslint-disable-next-line solid/reactivity
  createSignal<FormValue | null>(null),
  {
    name: "card-img-gen-form-value",
    storage: localStorage,
  },
);

const getInitialFormValue = (): FormValue => {
  return R.mergeDeep(
    R.mergeDeep(INITIAL_FORM_VALUE, persistedFormValue() || {}),
    formValueFromUrl,
  );
};

export const App = () => {
  const [config, setConfig] = createSignal<AppConfig>();
  const [metadata] = createResource(getMetadata);
  const versionList = () => metadata()?.availableVersions ?? [];
  const initialFormValue = getInitialFormValue();

  const [loading, setLoading] = createSignal(false);
  const [statusText, setStatusText] = createSignal<string>();
  const [renderError, setRenderError] = createSignal<string>();
  const [codeAnalyzerWarning, setCodeAnalyzerWarning] = createSignal<string>();
  const [renderFormat, setRenderFormat] = createSignal<RenderFormat>("png");
  const [previewUrl, setPreviewUrl] = createSignal<string>();
  const [renderedBlob, setRenderedBlob] = createSignal<Blob>();
  const [renderStats, setRenderStats] = createSignal<{
    width: number;
    height: number;
    elapsedMs: number;
    format: RenderFormat;
  }>();
  const [mobilePreviewing, setMobilePreviewing] = createSignal(false);

  let latestRenderSeq = 0;

  createEffect(() => {
    const url = previewUrl();
    onCleanup(() => {
      if (url) URL.revokeObjectURL(url);
    });
  });

  const remoteFetched = {
    version: initialFormValue.general.version,
    language: initialFormValue.general.language,
    data: null as AllRawData | null,
    overriddenKey: "" as string,
    overriddenData: null as AllRawData | null,
  };
  let cachedCodeAnalyzerResults: CodeAnalyzerResult[] | null = null;

  const runWasmRender = async (
    appConfig: AppConfig,
    format: RenderFormat,
    quality = 1.0,
    seq?: number,
  ) => {
    const result = await renderCardWithWasm(
      {
        data: appConfig.data,
        options: {
          mode: appConfig.mode,
          characterId: appConfig.characterId,
          actionCardId: appConfig.actionCardId,
          version: appConfig.version,
          language: appConfig.language,
          authorName: appConfig.authorName,
          authorImageUrl: appConfig.authorImageUrl,
          mirroredLayout: appConfig.mirroredLayout,
          cardbackImage: appConfig.cardbackImage,
          displayId: appConfig.displayId,
          displayStory: appConfig.displayStory,
          watermarkText: appConfig.watermarkText,
          adjustments: appConfig.adjustments,
          versionedActionCardSelection: appConfig.versionedActionCardSelection,
          debug: appConfig.debug,
          includeTalent: appConfig.includeTalent,
          renderFormat: format,
          renderQuality: quality,
        },
        codeAnalyzerResults: appConfig.codeAnalyzerResults,
      },
      (msg) => {
        if (seq === undefined || seq === latestRenderSeq) {
          setStatusText(msg);
        }
      },
    );

    if (seq !== undefined && seq !== latestRenderSeq) {
      return result;
    }

    const nextUrl = URL.createObjectURL(result.blob);
    setRenderedBlob(result.blob);
    setPreviewUrl(nextUrl);
    setRenderStats({
      width: result.width,
      height: result.height,
      elapsedMs: result.elapsedMs,
      format: result.format,
    });
    return result;
  };

  const onSubmitForm = async (newFormValue: FormValue) => {
    const seq = ++latestRenderSeq;
    if (import.meta.env.DEV) {
      console.log(newFormValue);
    }
    setPersistedFormValue({
      ...newFormValue,
      newItems: {
        characters: [],
        entities: [],
        keywords: [],
      },
      versionedActionCardSelection: [],
    });

    const prevVersion = remoteFetched.version;
    const newVersion = newFormValue.general.version;
    const prevLanguage = remoteFetched.language;
    const newLanguage = newFormValue.general.language;
    const shouldUpdateData = !(
      prevVersion === newVersion && prevLanguage === newLanguage
    );

    setCodeAnalyzerWarning();
    setRenderError();
    setLoading(true);
    setMobilePreviewing(true);

    try {
      const shouldFetchData = shouldUpdateData || !remoteFetched.data;
      const shouldFetchCode =
        newFormValue.general.debug && !cachedCodeAnalyzerResults;

      if (shouldFetchData) {
        setStatusText("加载卡牌数据中...");
        remoteFetched.version = newVersion;
        remoteFetched.language = newLanguage;
      }

      const dataPromise = shouldFetchData
        ? getData(newVersion, newLanguage)
        : Promise.resolve(remoteFetched.data!);

      const codeAnalyzerPromise = shouldFetchCode
        ? getCodeAnalyzerResults()
            .then((results) => {
              cachedCodeAnalyzerResults = results;
              return results;
            })
            .catch((error: unknown) => {
              console.error(error);
              const message =
                error instanceof Error ? error.message : String(error);
              setCodeAnalyzerWarning(
                `实现代码加载失败，已跳过 Code 区块：${message}`,
              );
              return undefined;
            })
        : Promise.resolve(
            newFormValue.general.debug
              ? cachedCodeAnalyzerResults || undefined
              : undefined,
          );

      const [remoteData, codeAnalyzerResults] = await Promise.all([
        dataPromise,
        codeAnalyzerPromise,
      ]);
      remoteFetched.data = remoteData;

      if (seq !== latestRenderSeq) return;

      const latestVersion = metadata()?.latestVersion ?? "v9999.0.0";
      const overrideKey = `${newVersion}:${latestVersion}:${newLanguage}`;
      if (
        shouldFetchData ||
        remoteFetched.overriddenKey !== overrideKey ||
        !remoteFetched.overriddenData
      ) {
        setStatusText("应用数据覆写中...");
        remoteFetched.overriddenData = await applyOverridesWithWasm(
          remoteData,
          newVersion,
          latestVersion,
          newLanguage,
          setStatusText,
        );
        remoteFetched.overriddenKey = overrideKey;
      }

      if (seq !== latestRenderSeq) return;

      const baseData = structuredClone(remoteFetched.overriddenData);
      const newItems = getNewItemData(newFormValue.newItems);
      baseData.characters.push(...newItems.characters);
      baseData.entities.push(...newItems.entities);
      baseData.keywords.push(...newItems.keywords);

      const nextConfig: AppConfig = {
        ...newFormValue.general,
        adjustments: newFormValue.adjustments,
        versionedActionCardSelection:
          newFormValue.versionedActionCardSelection,
        data: baseData,
        codeAnalyzerResults,
      };
      setConfig(nextConfig);

      await runWasmRender(nextConfig, renderFormat(), 1.0, seq);
    } catch (err) {
      console.error(err);
      if (seq === latestRenderSeq) {
        setRenderError(err instanceof Error ? err.message : String(err));
      }
    } finally {
      if (seq === latestRenderSeq) {
        setLoading(false);
        setStatusText();
      }
    }
  };

  const handleFormatChange = async (nextFormat: RenderFormat) => {
    setRenderFormat(nextFormat);
    const current = config();
    if (!current || loading()) return;
    const seq = ++latestRenderSeq;
    setLoading(true);
    setRenderError();
    try {
      await runWasmRender(current, nextFormat, 1.0, seq);
    } catch (err) {
      console.error(err);
      if (seq === latestRenderSeq) {
        setRenderError(err instanceof Error ? err.message : String(err));
      }
    } finally {
      if (seq === latestRenderSeq) {
        setLoading(false);
        setStatusText();
      }
    }
  };

  const filename = () => {
    const c = config();
    if (c?.mode === "character") {
      return (
        c.data.characters.find((char) => char.id === c.characterId)?.name ||
        "character"
      );
    }
    if (c?.mode === "singleActionCard") {
      return (
        c.data.entities.find((card) => card.id === c.actionCardId)?.name ||
        "action-card"
      );
    }
    if (c?.mode === "versionedActionCards") {
      return c.version || "vX.Y.Z";
    }
    if (c?.mode === "balanceAdjustment") {
      return "balance-adjustment";
    }
    return "card";
  };

  const downloadImage = async (blob: Blob, format: RenderFormat) => {
    const objectUrl = URL.createObjectURL(blob);
    const link = document.createElement("a");
    link.download = `${filename()}.${format}`;
    link.href = objectUrl;
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(objectUrl), 100);
  };

  const exportAndDownloadImage = async () => {
    const stats = renderStats();
    const currentBlob = renderedBlob();
    if (currentBlob && stats?.format === renderFormat()) {
      await downloadImage(currentBlob, renderFormat());
      return;
    }
    const currentConfig = config();
    if (!currentConfig) {
      alert("请先生成卡图");
      return;
    }
    setLoading(true);
    try {
      const res = await runWasmRender(currentConfig, renderFormat(), 1.0);
      await downloadImage(res.blob, res.format);
    } catch (err) {
      console.error(err);
      alert("导出图片失败");
    } finally {
      setLoading(false);
      setStatusText();
    }
  };

  const codeAnalyzerIndex = createMemo(() =>
    indexCodeAnalyzerResults(config()?.codeAnalyzerResults),
  );

  onMount(() => {
    void ensureWasmRenderer().catch((e) => console.warn(e));
    // Desktop preview: Forms' initial createEffect triggers submitOp on mount.
    // If mobile preview isn't visible initially, still preload default data cleanly.
    const isDesktop = window.matchMedia("(min-width: 48rem)").matches;
    if (!isDesktop) {
      setLoading(true);
      setStatusText("加载卡牌数据中...");
      getData(remoteFetched.version, remoteFetched.language)
        .then(async (data) => {
          remoteFetched.data = data;
          const latestVersion = metadata()?.latestVersion ?? "v9999.0.0";
          const overridden = await applyOverridesWithWasm(
            data,
            remoteFetched.version,
            latestVersion,
            remoteFetched.language,
          );
          remoteFetched.overriddenData = overridden;
          remoteFetched.overriddenKey = `${remoteFetched.version}:${latestVersion}:${remoteFetched.language}`;
          setConfig({
            ...initialFormValue.general,
            adjustments: initialFormValue.adjustments,
            versionedActionCardSelection:
              initialFormValue.versionedActionCardSelection,
            data: overridden,
          });
        })
        .catch((e) => {
          console.error(e);
          setRenderError(e instanceof Error ? e.message : "加载数据失败");
        })
        .finally(() => {
          setLoading(false);
          setStatusText();
        });
    }
  });

  const renderImage = async (data: RenderAppOption) => {
    const fmt = data.render?.format || "png";
    const quality = data.render?.quality ?? 1.0;
    const res = await renderCardWithWasm({
      data: data.data,
      options: {
        ...data,
        renderFormat: fmt,
        renderQuality: quality,
      },
      codeAnalyzerResults: data.codeAnalyzerResults,
    });
    const buffer = new Uint8Array(await res.blob.arrayBuffer());
    return `data:${res.blob.type};base64,${buffer.toBase64()}`;
  };

  onMount(() => {
    window.renderCardImage = renderImage;
  });

  return (
    <GlobalSettings.Provider
      value={{
        allData: () => config()?.data || EMPTY_DATA,
        language: () => config()?.language || "CHS",
        cardbackImage: () =>
          config()?.cardbackImage || INITIAL_FORM_VALUE.general.cardbackImage,
        displayStory: () => !!config()?.displayStory,
        displayId: () => !!config()?.displayId,
        debug: () => !!config()?.debug,
        codeAnalyzerIndex,
      }}
    >
      <div
        class="relative h-[100vh] w-[100vw] flex flex-col min-h-0 md:min-w-0 md:flex-row content-center items-center md:overflow-hidden"
        bool:data-dev={import.meta.env.DEV}
      >
        <div class="h-full w-full md:w-[50%] flex flex-col items-start">
          <header class="flex flex-row prose items-center m-4 gap-3">
            <h1 class="mb-0">卡图生成</h1>
            <span class="badge badge-soft badge-primary badge-sm">
              Rust WASM
            </span>
          </header>
          <Show when={codeAnalyzerWarning()}>
            <div class="alert alert-warning mx-4 mb-2" role="alert">
              <span>{codeAnalyzerWarning()}</span>
            </div>
          </Show>
          <Forms
            initialValue={initialFormValue}
            versionList={metadata.state === "ready" ? versionList() : []}
            loading={loading()}
            onSubmit={onSubmitForm}
          />
        </div>
        <input type="checkbox" checked={mobilePreviewing()} hidden />
        <div class="preview-container">
          <div class="sticky top-2 z-10 flex flex-row justify-end items-center gap-2 px-4 py-2 pointer-events-none">
            <div class="pointer-events-auto flex flex-row items-center gap-2 bg-base-100/85 backdrop-blur-sm px-2.5 py-1.5 rounded-box shadow-sm border border-base-300/60">
              <Show when={renderStats()}>
                {(stats) => (
                  <span class="text-xs text-base-content/70 tabular-nums whitespace-nowrap shrink-0 hidden sm:inline">
                    {stats().width}×{stats().height} ·{" "}
                    {Math.round(stats().elapsedMs)} ms
                  </span>
                )}
              </Show>
              <select
                class="select select-xs select-bordered shrink-0 w-auto"
                aria-label="输出格式"
                value={renderFormat()}
                disabled={loading()}
                onChange={(e) =>
                  handleFormatChange(e.currentTarget.value as RenderFormat)
                }
              >
                <option value="png">PNG</option>
                <option value="jpeg">JPEG</option>
                <option value="webp">WebP</option>
              </select>
              <button
                type="button"
                class="btn btn-xs btn-soft btn-secondary"
                disabled={!renderedBlob() || loading()}
                onClick={exportAndDownloadImage}
              >
                导出图片
              </button>
              <button
                type="button"
                class="btn btn-xs btn-soft btn-accent md:hidden"
                onClick={() => setMobilePreviewing(false)}
              >
                &times;
              </button>
            </div>
          </div>

          <div class="relative min-h-[calc(100vh-3.5rem)] flex items-start justify-center p-4 pt-2">
            <Show when={renderError()}>
              {(err) => (
                <div class="alert alert-error max-w-lg mt-8" role="alert">
                  <span>渲染失败：{err()}</span>
                </div>
              )}
            </Show>
            <Show
              when={previewUrl()}
              fallback={
                <Show when={!renderError()}>
                  <div class="flex flex-col items-center justify-center gap-3 py-24 text-base-content/70">
                    <span class="loading loading-spinner loading-lg" />
                    <span class="text-sm">
                      {statusText() || "等待生成卡图..."}
                    </span>
                  </div>
                </Show>
              }
            >
              {(url) => (
                <img
                  src={url()}
                  alt="卡图预览"
                  class="w-full h-auto block select-none shadow-md rounded-sm"
                />
              )}
            </Show>
            <Show when={loading() && previewUrl()}>
              <div class="fixed md:absolute inset-0 bg-base-100/60 backdrop-blur-[1px] flex flex-col items-center justify-center gap-2 z-5">
                <span class="loading loading-spinner loading-md" />
                <span class="text-sm font-medium text-base-content">
                  {statusText() || "渲染中..."}
                </span>
              </div>
            </Show>
          </div>
        </div>
      </div>
    </GlobalSettings.Provider>
  );
};
