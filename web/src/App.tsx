import {
  createEffect,
  createMemo,
  createResource,
  createSignal,
  For,
  onCleanup,
  onMount,
  Show,
} from "solid-js";
import { createStore, reconcile, unwrap } from "solid-js/store";
import { BalancePanel } from "./components/BalancePanel";
import { BasicConfigPanel } from "./components/BasicConfigPanel";
import { DiyEditorPanel } from "./components/DiyEditorPanel";
import {
  DownloadIcon,
  RotateCcwIcon,
  SparklesIcon,
  UploadIcon,
} from "./components/Icons";
import { PreviewStage } from "./components/PreviewStage";
import {
  getCodeAnalyzerResults,
  getData,
  getMetadata,
} from "./lib/api";
import { buildNewItemsRawData } from "./lib/cardHelpers";
import { DEFAULT_GENERAL_CONFIG } from "./lib/constants";
import {
  type AllRawData,
  type Language,
  type RenderFormat,
  type RenderMode,
  type StudioConfig,
  type Version,
  VERSION_REGEX,
} from "./lib/types";
import {
  initWorker,
  renderCardCached,
  renderCardDirect,
  setWorkerBaseData,
  setWorkerCodeResults,
  type RenderedImageResult,
} from "./lib/workerClient";

const STORAGE_KEY = "card-img-gen-studio-v2";

const EMPTY_DATA: AllRawData = {
  keywords: [],
  characters: [],
  entities: [],
};

const EMPTY_STUDIO_CONFIG: StudioConfig = {
  general: DEFAULT_GENERAL_CONFIG,
  newItems: {
    characters: [],
    entities: [],
    keywords: [],
  },
  adjustments: [],
  versionedActionCardSelection: [],
};

function loadInitialConfig(): StudioConfig {
  let saved: Partial<StudioConfig> = {};
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) {
      saved = JSON.parse(raw) as Partial<StudioConfig>;
    }
  } catch {
    // ignore corrupt storage
  }

  const search = new URLSearchParams(window.location.search);
  let versionFromUrl = search.get("version") || undefined;
  if (versionFromUrl && !VERSION_REGEX.test(versionFromUrl)) {
    versionFromUrl = "latest";
  }

  const charIdParam = Number(search.get("character_id"));
  const acIdParam = Number(search.get("action_card_id"));

  return {
    general: {
      ...DEFAULT_GENERAL_CONFIG,
      ...(saved.general ?? {}),
      ...(Number.isFinite(charIdParam) && charIdParam > 0
        ? { characterId: charIdParam }
        : {}),
      ...(Number.isFinite(acIdParam) && acIdParam > 0
        ? { actionCardId: acIdParam }
        : {}),
      ...(versionFromUrl ? { version: versionFromUrl as Version } : {}),
    },
    newItems: {
      characters: saved.newItems?.characters ?? [],
      entities: saved.newItems?.entities ?? [],
      keywords: saved.newItems?.keywords ?? [],
    },
    adjustments: saved.adjustments ?? [],
    versionedActionCardSelection: saved.versionedActionCardSelection ?? [],
  };
}

function blobToDataUrl(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () =>
      typeof reader.result === "string"
        ? resolve(reader.result)
        : reject(new Error("DataURL conversion failed"));
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(blob);
  });
}

type EditorTab = "basic" | "balance" | "diy";

export const App = () => {
  const [config, setConfig] = createStore<StudioConfig>(loadInitialConfig());
  const [editorTab, setEditorTab] = createSignal<EditorTab>("basic");
  const [mobilePane, setMobilePane] = createSignal<"editor" | "preview">(
    "editor",
  );

  const [format, setFormat] = createSignal<RenderFormat>("png");
  const [quality, setQuality] = createSignal(0.92);

  const [metadata] = createResource(getMetadata);
  const [baseData, setBaseData] = createSignal<AllRawData>(EMPTY_DATA);
  const [loading, setLoading] = createSignal(false);
  const [statusText, setStatusText] = createSignal<string>();
  const [renderError, setRenderError] = createSignal<string>();
  const [codeWarning, setCodeWarning] = createSignal<string>();
  const [previewUrl, setPreviewUrl] = createSignal<string>();
  const [renderResult, setRenderResult] = createSignal<RenderedImageResult>();

  // Non-reactive state to prevent re-triggering Solid effects when a render completes
  let loadedDataKey = "";
  let codeLoaded = false;
  let latestSeq = 0;
  let hasScheduledOnce = false;
  let lastQueuedSig = "";
  let debounceTimer: ReturnType<typeof setTimeout> | undefined;
  let importInputEl!: HTMLInputElement;

  createEffect(() => {
    const url = previewUrl();
    onCleanup(() => {
      if (url) URL.revokeObjectURL(url);
    });
  });

  const mergedDataForUi = createMemo<AllRawData>(() => {
    const base = baseData();
    const extra = buildNewItemsRawData(unwrap(config.newItems));
    if (
      extra.characters.length === 0 &&
      extra.entities.length === 0 &&
      extra.keywords.length === 0
    ) {
      return base;
    }
    return {
      characters: [...base.characters, ...extra.characters],
      entities: [...base.entities, ...extra.entities],
      keywords: [...base.keywords, ...extra.keywords],
    };
  });

  createEffect(() => {
    const snap = {
      general: unwrap(config.general),
      adjustments: unwrap(config.adjustments),
      versionedActionCardSelection: unwrap(config.versionedActionCardSelection),
    };
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(snap));
    } catch {
      // ignore quota errors
    }
  });

  const performRender = async () => {
    const seq = ++latestSeq;
    const general = unwrap(config.general);
    const adjustments = unwrap(config.adjustments);
    const versionedSel = unwrap(config.versionedActionCardSelection);
    const newItemsRaw = buildNewItemsRawData(unwrap(config.newItems));
    const hasDiy =
      newItemsRaw.characters.length > 0 ||
      newItemsRaw.entities.length > 0 ||
      newItemsRaw.keywords.length > 0;

    setLoading(true);
    setRenderError();
    setCodeWarning();

    try {
      const dataKey = `${general.version}:${general.language}`;
      if (loadedDataKey !== dataKey) {
        setStatusText(`加载卡牌数据 (${general.version})...`);
        const [raw, meta] = await Promise.all([
          getData(general.version, general.language),
          getMetadata().catch(() => null),
        ]);
        const latestVersion = meta?.latestVersion ?? "v9999.0.0";
        if (seq !== latestSeq) return;
        const overridden = await setWorkerBaseData(
          raw,
          general.version,
          latestVersion,
          general.language,
          (msg) => {
            if (seq === latestSeq) setStatusText(msg);
          },
        );
        if (seq !== latestSeq) return;
        loadedDataKey = dataKey;
        setBaseData(overridden);
      }

      if (general.debug && !codeLoaded) {
        try {
          setStatusText("加载实现代码索引...");
          const results = await getCodeAnalyzerResults();
          await setWorkerCodeResults(results);
          codeLoaded = true;
        } catch (err) {
          console.warn(err);
          if (seq === latestSeq) {
            setCodeWarning(
              `实现代码加载失败，已跳过 Code 区块：${err instanceof Error ? err.message : String(err)}`,
            );
          }
        }
      }

      if (seq !== latestSeq) return;

      const res = await renderCardCached(
        {
          mode: general.mode,
          characterId: general.characterId,
          actionCardId: general.actionCardId,
          version: general.version,
          language: general.language,
          cardbackImage: general.cardbackImage,
          authorName: general.authorName,
          authorImageUrl: general.authorImageUrl,
          displayId: general.displayId,
          displayStory: general.displayStory,
          mirroredLayout: general.mirroredLayout,
          debug: general.debug,
          renderFormat: format(),
          renderQuality: quality(),
          watermarkText: general.watermarkText,
          includeTalent: general.includeTalent,
          versionedActionCardSelection: versionedSel,
          adjustments,
        },
        hasDiy ? newItemsRaw : null,
        (msg) => {
          if (seq === latestSeq) setStatusText(msg);
        },
      );

      if (seq !== latestSeq) return;
      const nextUrl = URL.createObjectURL(res.blob);
      setRenderResult(res);
      setPreviewUrl(nextUrl);
    } catch (err) {
      console.error(err);
      if (seq === latestSeq) {
        setRenderError(err instanceof Error ? err.message : String(err));
      }
    } finally {
      if (seq === latestSeq) {
        setLoading(false);
        setStatusText();
      }
    }
  };

  // Auto-render ONLY when user-editable config / output format / quality changes
  createEffect(() => {
    const sig = JSON.stringify({
      general: config.general,
      newItems: config.newItems,
      adjustments: config.adjustments,
      versionedActionCardSelection: config.versionedActionCardSelection,
      format: format(),
      quality: quality(),
    });
    if (sig === lastQueuedSig) return;
    lastQueuedSig = sig;

    const delay = hasScheduledOnce ? 220 : 10;
    hasScheduledOnce = true;

    if (debounceTimer) clearTimeout(debounceTimer);
    debounceTimer = setTimeout(() => {
      void performRender();
    }, delay);
  });

  onCleanup(() => {
    if (debounceTimer) clearTimeout(debounceTimer);
  });

  onMount(() => {
    void initWorker().catch((e) => console.warn(e));
    window.renderCardImage = async (opt) => {
      const res = await renderCardDirect(
        opt.data,
        {
          mode: opt.mode,
          characterId: opt.characterId ?? 0,
          actionCardId: opt.actionCardId ?? 0,
          version: opt.version,
          language: opt.language,
          cardbackImage: opt.cardbackImage,
          authorName: opt.authorName,
          authorImageUrl: opt.authorImageUrl,
          displayId: opt.displayId ?? true,
          displayStory: opt.displayStory ?? true,
          mirroredLayout: opt.mirroredLayout ?? false,
          debug: opt.debug ?? false,
          renderFormat: opt.render?.format ?? "png",
          renderQuality: opt.render?.quality ?? 1.0,
          watermarkText: opt.watermarkText,
          includeTalent: opt.includeTalent ?? false,
          versionedActionCardSelection: opt.versionedActionCardSelection,
          adjustments: opt.adjustments ?? [],
        },
        opt.codeAnalyzerResults,
      );
      return await blobToDataUrl(res.blob);
    };
  });

  const downloadFilename = () => {
    const g = config.general;
    const data = mergedDataForUi();
    if (g.mode === "character") {
      return (
        data.characters.find((c) => c.id === g.characterId)?.name ||
        `character-${g.characterId}`
      );
    }
    if (g.mode === "singleActionCard") {
      return (
        data.entities.find((e) => e.id === g.actionCardId)?.name ||
        `action-${g.actionCardId}`
      );
    }
    if (g.mode === "versionedActionCards") return g.version || "versioned-cards";
    return "balance-adjustment";
  };

  const handleDownload = () => {
    const res = renderResult();
    if (!res) return;
    const url = URL.createObjectURL(res.blob);
    const link = document.createElement("a");
    link.href = url;
    link.download = `${downloadFilename()}.${res.format}`;
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(url), 150);
  };

  const handleExportJson = () => {
    const payload: StudioConfig = {
      general: unwrap(config.general),
      newItems: unwrap(config.newItems),
      adjustments: unwrap(config.adjustments),
      versionedActionCardSelection: unwrap(config.versionedActionCardSelection),
    };
    const blob = new Blob([JSON.stringify(payload, null, 2)], {
      type: "application/json",
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `card-studio-${Date.now()}.json`;
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 150);
  };

  const handleImportJson = async (e: Event) => {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    try {
      const parsed = JSON.parse(await file.text()) as Partial<StudioConfig>;
      setConfig(
        reconcile({
          general: {
            ...DEFAULT_GENERAL_CONFIG,
            ...(parsed.general ?? {}),
          },
          newItems: {
            characters: parsed.newItems?.characters ?? [],
            entities: parsed.newItems?.entities ?? [],
            keywords: parsed.newItems?.keywords ?? [],
          },
          adjustments: parsed.adjustments ?? [],
          versionedActionCardSelection:
            parsed.versionedActionCardSelection ?? [],
        }),
      );
    } catch {
      alert("无法解析 JSON 配置文件");
    } finally {
      input.value = "";
    }
  };

  const versionOptions = createMemo(() => {
    const list: { value: string; label: string }[] = [
      { value: "latest", label: "最新 (latest)" },
    ];
    const available = metadata()?.availableVersions ?? [];
    for (const v of available) {
      list.push({ value: v, label: v });
    }
    if (
      config.general.version !== "latest" &&
      !available.includes(config.general.version)
    ) {
      list.push({
        value: config.general.version,
        label: config.general.version,
      });
    }
    return list;
  });

  const modes: { value: RenderMode; label: string }[] = [
    { value: "character", label: "角色卡" },
    { value: "singleActionCard", label: "行动卡" },
    { value: "versionedActionCards", label: "版本新增" },
    { value: "balanceAdjustment", label: "平衡调整" },
  ];

  return (
    <div class="h-screen w-screen flex flex-col bg-sidebar text-label overflow-hidden">
      {/* Unified macOS Translucent Window Toolbar */}
      <header class="shrink-0 h-[52px] px-3.5 md:px-5 border-b border-black/[0.08] bg-white/85 backdrop-blur-xl flex items-center justify-between gap-3 z-30">
        {/* App Identity */}
        <div class="flex items-center gap-2.5 min-w-0">
          <div class="w-7 h-7 rounded-[8px] bg-apple-blue/12 flex items-center justify-center text-apple-blue shrink-0">
            <SparklesIcon class="w-4 h-4" />
          </div>
          <h1 class="text-[15px] font-semibold tracking-tight text-label truncate">
            七圣召唤 · 卡图工坊
          </h1>
        </div>

        {/* Center Apple Segmented Control */}
        <nav
          aria-label="渲染模式"
          class="hidden lg:flex items-center p-[3px] rounded-[9px] bg-black/[0.06] gap-0.5"
        >
          <For each={modes}>
            {(m) => (
              <button
                type="button"
                onClick={() => setConfig("general", "mode", m.value)}
                class={`px-3.5 py-1 rounded-[7px] text-[13px] font-medium transition cursor-pointer ${
                  config.general.mode === m.value
                    ? "bg-white text-label shadow-[0_1px_3px_rgba(0,0,0,0.12),0_0.5px_1px_rgba(0,0,0,0.06)]"
                    : "text-label-secondary hover:text-label"
                }`}
              >
                {m.label}
              </button>
            )}
          </For>
        </nav>

        {/* Right Toolbar Controls */}
        <div class="flex items-center gap-2 shrink-0">
          <select
            aria-label="数据版本"
            value={config.general.version}
            onChange={(e) =>
              setConfig("general", "version", e.currentTarget.value as Version)
            }
            class="h-8 px-2.5 text-[12px] font-medium rounded-[8px] bg-black/[0.05] hover:bg-black/[0.08] text-label max-w-[125px] focus:outline-none focus-visible:ring-2 focus-visible:ring-apple-blue/40 transition cursor-pointer"
          >
            <For each={versionOptions()}>
              {(opt) => <option value={opt.value}>{opt.label}</option>}
            </For>
          </select>

          <div class="flex items-center rounded-[8px] bg-black/[0.06] p-[2px] text-[12px]">
            {(["CHS", "EN"] as Language[]).map((lang) => (
              <button
                type="button"
                onClick={() => setConfig("general", "language", lang)}
                class={`px-2.5 py-0.5 rounded-[6px] font-medium transition cursor-pointer ${
                  config.general.language === lang
                    ? "bg-white text-label shadow-[0_1px_2px_rgba(0,0,0,0.12)]"
                    : "text-label-secondary hover:text-label"
                }`}
              >
                {lang === "CHS" ? "中" : "EN"}
              </button>
            ))}
          </div>

          <div class="hidden sm:flex items-center gap-1">
            <button
              type="button"
              onClick={() => importInputEl.click()}
              title="导入配置 JSON"
              class="h-8 w-8 inline-flex items-center justify-center rounded-[8px] hover:bg-black/[0.06] text-label-secondary hover:text-label transition cursor-pointer"
            >
              <UploadIcon class="w-4 h-4" />
            </button>
            <button
              type="button"
              onClick={handleExportJson}
              title="导出配置 JSON"
              class="h-8 w-8 inline-flex items-center justify-center rounded-[8px] hover:bg-black/[0.06] text-label-secondary hover:text-label transition cursor-pointer"
            >
              <DownloadIcon class="w-4 h-4" />
            </button>
          </div>
          <input
            ref={importInputEl}
            type="file"
            accept="application/json"
            class="hidden"
            onChange={handleImportJson}
          />
        </div>
      </header>

      {/* Mobile Segmented Pane Switcher */}
      <div class="md:hidden shrink-0 px-3 py-2 border-b border-black/[0.08] bg-white/80">
        <div class="flex p-[3px] rounded-[9px] bg-black/[0.06]">
          <button
            type="button"
            onClick={() => setMobilePane("editor")}
            class={`flex-1 py-1 text-[12px] font-medium rounded-[7px] transition ${
              mobilePane() === "editor"
                ? "bg-white text-label shadow-[0_1px_2px_rgba(0,0,0,0.12)]"
                : "text-label-secondary"
            }`}
          >
            检查器
          </button>
          <button
            type="button"
            onClick={() => setMobilePane("preview")}
            class={`flex-1 py-1 text-[12px] font-medium rounded-[7px] transition ${
              mobilePane() === "preview"
                ? "bg-white text-label shadow-[0_1px_2px_rgba(0,0,0,0.12)]"
                : "text-label-secondary"
            }`}
          >
            预览
          </button>
        </div>
      </div>

      {/* Main Split View: macOS Inspector Sidebar + Preview Stage */}
      <main class="flex-1 min-h-0 flex flex-row overflow-hidden">
        <aside
          class={`w-full md:w-[372px] lg:w-[392px] shrink-0 h-full flex flex-col border-r border-black/[0.08] bg-sidebar ${
            mobilePane() === "editor" ? "flex" : "hidden md:flex"
          }`}
        >
          {/* Tablet Mode Switcher */}
          <div class="lg:hidden shrink-0 px-3.5 pt-2.5 flex gap-1 overflow-x-auto">
            <For each={modes}>
              {(m) => (
                <button
                  type="button"
                  onClick={() => setConfig("general", "mode", m.value)}
                  class={`px-2.5 py-1 rounded-[7px] text-[12px] font-medium whitespace-nowrap transition ${
                    config.general.mode === m.value
                      ? "bg-white text-label shadow-2xs"
                      : "text-label-secondary hover:text-label"
                  }`}
                >
                  {m.label}
                </button>
              )}
            </For>
          </div>

          {/* Inspector Sub-tabs Segmented Control */}
          <div class="shrink-0 px-3.5 pt-3 pb-2">
            <div class="flex p-[3px] rounded-[9px] bg-black/[0.06]">
              {(
                [
                  ["basic", "基础"],
                  ["balance", `平衡调整 (${config.adjustments.length})`],
                  [
                    "diy",
                    `DIY 新卡 (${
                      config.newItems.characters.length +
                      config.newItems.entities.length
                    })`,
                  ],
                ] as const
              ).map(([key, label]) => (
                <button
                  type="button"
                  onClick={() => setEditorTab(key)}
                  class={`flex-1 py-1 px-2 rounded-[7px] text-[12px] font-medium transition cursor-pointer ${
                    editorTab() === key
                      ? "bg-white text-label shadow-[0_1px_3px_rgba(0,0,0,0.12)]"
                      : "text-label-secondary hover:text-label"
                  }`}
                >
                  {label}
                </button>
              ))}
            </div>
          </div>

          <Show when={codeWarning()}>
            <div class="mx-3.5 mt-1 rounded-[10px] border border-amber-200 bg-amber-50 px-3 py-2 text-[12px] text-amber-800">
              {codeWarning()}
            </div>
          </Show>

          {/* Scrollable Inset Grouped Form */}
          <div class="flex-1 overflow-y-auto thin-scroll px-3.5 py-3">
            <Show when={editorTab() === "basic"}>
              <BasicConfigPanel
                general={config.general}
                versionedSelection={config.versionedActionCardSelection}
                data={mergedDataForUi()}
                newItems={config.newItems}
                onUpdateGeneral={(k, v) => setConfig("general", k, v)}
                onSetVersionedSelection={(sel) =>
                  setConfig("versionedActionCardSelection", sel)
                }
                onOpenTab={(t) => setEditorTab(t)}
              />
            </Show>

            <Show when={editorTab() === "balance"}>
              <BalancePanel
                adjustments={config.adjustments}
                data={mergedDataForUi()}
                language={config.general.language}
                version={config.general.version}
                onChange={(next) => setConfig("adjustments", next)}
                onPreviewBalance={() => {
                  setConfig("general", "mode", "balanceAdjustment");
                  setMobilePane("preview");
                }}
              />
            </Show>

            <Show when={editorTab() === "diy"}>
              <DiyEditorPanel
                newItems={config.newItems}
                language={config.general.language}
                onChange={(next) => setConfig("newItems", next)}
                onPreviewCharacter={(id) => {
                  setConfig("general", {
                    mode: "character",
                    characterId: id,
                  });
                  setMobilePane("preview");
                }}
                onPreviewActionCard={(id) => {
                  setConfig("general", {
                    mode: "singleActionCard",
                    actionCardId: id,
                  });
                  setMobilePane("preview");
                }}
              />
            </Show>
          </div>

          {/* Quiet Apple Status Footer */}
          <div class="shrink-0 h-11 px-3.5 border-t border-black/[0.08] bg-white/75 backdrop-blur-md flex items-center justify-between text-[12px]">
            <button
              type="button"
              onClick={() => setConfig(reconcile(EMPTY_STUDIO_CONFIG))}
              class="text-label-secondary hover:text-label transition cursor-pointer"
            >
              重置默认
            </button>
            <div class="flex items-center gap-2 text-label-secondary">
              <span class="tabular-nums">
                {loading() ? "渲染中…" : "已就绪"}
              </span>
              <button
                type="button"
                disabled={loading()}
                onClick={() => {
                  setMobilePane("preview");
                  void performRender();
                }}
                title="手动刷新渲染"
                class="w-7 h-7 inline-flex items-center justify-center rounded-[7px] hover:bg-black/[0.06] text-label-secondary hover:text-label disabled:opacity-40 transition cursor-pointer"
              >
                <RotateCcwIcon
                  class={`w-3.5 h-3.5 ${loading() ? "animate-spin" : ""}`}
                />
              </button>
            </div>
          </div>
        </aside>

        {/* Right Interactive Canvas Stage */}
        <div
          class={`flex-1 min-w-0 h-full ${
            mobilePane() === "preview" ? "flex" : "hidden md:flex"
          }`}
        >
          <PreviewStage
            previewUrl={previewUrl()}
            result={renderResult()}
            loading={loading()}
            statusText={statusText()}
            error={renderError()}
            format={format()}
            quality={quality()}
            onFormatChange={(fmt) => setFormat(fmt)}
            onQualityChange={(q) => setQuality(q)}
            onDownload={handleDownload}
          />
        </div>
      </main>
    </div>
  );
};
