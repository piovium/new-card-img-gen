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
import { DownloadIcon, SparklesIcon, UploadIcon } from "./components/Icons";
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

  let loadedDataKey = "";
  let codeLoaded = false;
  let latestSeq = 0;
  let debounceTimer: ReturnType<typeof setTimeout> | undefined;
  let importInputEl!: HTMLInputElement;

  createEffect(() => {
    const url = previewUrl();
    onCleanup(() => {
      if (url) URL.revokeObjectURL(url);
    });
  });

  // Merge base data + DIY items cleanly for search dropdowns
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

  // Persist user settings cleanly (omit large uploaded data URIs from newItems if needed, keep general & adjustments)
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

    const latestVersion = metadata()?.latestVersion ?? "v9999.0.0";
    const dataKey = `${general.version}:${latestVersion}:${general.language}`;

    setLoading(true);
    setRenderError();
    setCodeWarning();

    try {
      // 1. Ensure base data is loaded and synced into the WASM worker once per version/lang
      if (loadedDataKey !== dataKey) {
        setStatusText(`拉取静态数据 (${general.version} / ${general.language})...`);
        const raw = await getData(general.version, general.language);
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

      // 2. Sync debug code analyzer results if enabled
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

      // 3. Render via cached WASM Worker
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

  // Auto-render whenever relevant reactive config or output format/quality changes (debounced 220ms)
  createEffect(() => {
    // Track all config fields explicitly by JSON serialization of reactive values
    const _sig = JSON.stringify({
      general: config.general,
      newItems: config.newItems,
      adjustments: config.adjustments,
      versionedActionCardSelection: config.versionedActionCardSelection,
      format: format(),
      quality: quality(),
      latest: metadata()?.latestVersion ?? "",
    });
    void _sig;

    if (debounceTimer) clearTimeout(debounceTimer);
    debounceTimer = setTimeout(() => {
      void performRender();
    }, previewUrl() ? 220 : 10);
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
      { value: "latest", label: "最新版本 (latest)" },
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
    <div class="h-screen w-screen flex flex-col bg-canvas text-ink overflow-hidden">
      {/* Top Studio Header */}
      <header class="shrink-0 h-14 px-3 md:px-5 border-b border-border bg-panel flex items-center justify-between gap-3">
        <div class="flex items-center gap-2.5 min-w-0">
          <div class="w-8 h-8 rounded-lg bg-accent-soft border border-accent/25 flex items-center justify-center text-accent shrink-0">
            <SparklesIcon class="w-4 h-4" />
          </div>
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <h1 class="text-sm md:text-base font-bold tracking-tight text-ink truncate">
                七圣召唤 · 卡图工坊
              </h1>
              <span class="hidden sm:inline-block px-1.5 py-0.5 rounded bg-emerald-50 border border-emerald-200 text-[10px] font-mono font-semibold text-emerald-800 shrink-0">
                Rust WASM Worker
              </span>
            </div>
          </div>
        </div>

        {/* Center Mode Switcher (desktop) */}
        <nav
          aria-label="渲染模式"
          class="hidden lg:flex items-center p-1 rounded-xl bg-canvas border border-border gap-0.5"
        >
          <For each={modes}>
            {(m) => (
              <button
                type="button"
                onClick={() => setConfig("general", "mode", m.value)}
                class={`px-3 py-1 rounded-lg text-xs font-medium transition cursor-pointer ${
                  config.general.mode === m.value
                    ? "bg-panel text-ink shadow-2xs border border-border/60"
                    : "text-ink-muted hover:text-ink"
                }`}
              >
                {m.label}
              </button>
            )}
          </For>
        </nav>

        {/* Right Global Controls: Version, Language, Import/Export */}
        <div class="flex items-center gap-1.5 md:gap-2 shrink-0">
          <select
            aria-label="数据版本"
            value={config.general.version}
            onChange={(e) =>
              setConfig("general", "version", e.currentTarget.value as Version)
            }
            class="px-2 py-1 text-xs rounded-lg border border-border bg-panel-subtle text-ink max-w-[125px] focus:outline-none focus:border-accent"
          >
            <For each={versionOptions()}>
              {(opt) => <option value={opt.value}>{opt.label}</option>}
            </For>
          </select>

          <div class="flex items-center rounded-lg border border-border bg-panel-subtle p-0.5 text-xs">
            {(["CHS", "EN"] as Language[]).map((lang) => (
              <button
                type="button"
                onClick={() => setConfig("general", "language", lang)}
                class={`px-2 py-0.5 rounded-md font-medium transition cursor-pointer ${
                  config.general.language === lang
                    ? "bg-panel text-ink shadow-2xs"
                    : "text-ink-muted hover:text-ink"
                }`}
              >
                {lang === "CHS" ? "中" : "EN"}
              </button>
            ))}
          </div>

          <button
            type="button"
            onClick={() => importInputEl.click()}
            title="导入配置 JSON"
            class="hidden sm:inline-flex items-center gap-1 px-2 py-1.5 rounded-lg border border-border bg-panel hover:bg-panel-subtle text-xs text-ink-muted hover:text-ink"
          >
            <UploadIcon class="w-3.5 h-3.5" />
            <span class="hidden xl:inline">导入</span>
          </button>
          <button
            type="button"
            onClick={handleExportJson}
            title="导出配置 JSON"
            class="hidden sm:inline-flex items-center gap-1 px-2 py-1.5 rounded-lg border border-border bg-panel hover:bg-panel-subtle text-xs text-ink-muted hover:text-ink"
          >
            <DownloadIcon class="w-3.5 h-3.5" />
            <span class="hidden xl:inline">导出</span>
          </button>
          <input
            ref={importInputEl}
            type="file"
            accept="application/json"
            class="hidden"
            onChange={handleImportJson}
          />
        </div>
      </header>

      {/* Mobile Pane Toggle */}
      <div class="md:hidden shrink-0 flex items-center gap-2 px-3 py-2 border-b border-border bg-panel-subtle">
        <div class="flex flex-1 p-0.5 rounded-lg bg-canvas border border-border">
          <button
            type="button"
            onClick={() => setMobilePane("editor")}
            class={`flex-1 py-1 text-xs font-medium rounded-md ${
              mobilePane() === "editor" ? "bg-panel text-ink shadow-2xs" : "text-ink-muted"
            }`}
          >
            配置编辑
          </button>
          <button
            type="button"
            onClick={() => setMobilePane("preview")}
            class={`flex-1 py-1 text-xs font-medium rounded-md ${
              mobilePane() === "preview" ? "bg-panel text-ink shadow-2xs" : "text-ink-muted"
            }`}
          >
            实时预览
          </button>
        </div>
      </div>

      {/* Main Split Workspace */}
      <main class="flex-1 min-h-0 flex flex-row overflow-hidden">
        {/* Left Editor Panel */}
        <aside
          class={`w-full md:w-[440px] lg:w-[480px] shrink-0 h-full flex flex-col border-r border-border bg-canvas ${
            mobilePane() === "editor" ? "flex" : "hidden md:flex"
          }`}
        >
          {/* Compact Mode Bar for tablet (< lg) */}
          <div class="lg:hidden shrink-0 px-3 pt-2.5 flex gap-1 overflow-x-auto">
            <For each={modes}>
              {(m) => (
                <button
                  type="button"
                  onClick={() => setConfig("general", "mode", m.value)}
                  class={`px-2.5 py-1 rounded-lg text-xs font-medium border whitespace-nowrap ${
                    config.general.mode === m.value
                      ? "bg-panel border-accent text-ink"
                      : "bg-panel-subtle border-border text-ink-muted"
                  }`}
                >
                  {m.label}
                </button>
              )}
            </For>
          </div>

          {/* Editor Sub-tabs */}
          <div class="shrink-0 px-4 pt-3 pb-2 flex items-center gap-4 border-b border-border bg-canvas">
            {(
              [
                ["basic", "基础配置"],
                ["balance", `平衡性调整 (${config.adjustments.length})`],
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
                class={`pb-2 -mb-2.5 text-xs md:text-sm font-medium border-b-2 transition cursor-pointer ${
                  editorTab() === key
                    ? "border-accent text-ink"
                    : "border-transparent text-ink-muted hover:text-ink"
                }`}
              >
                {label}
              </button>
            ))}
          </div>

          <Show when={codeWarning()}>
            <div class="mx-4 mt-3 rounded-lg border border-amber-200 bg-amber-50 px-3 py-2 text-xs text-amber-800">
              {codeWarning()}
            </div>
          </Show>

          {/* Scrollable Form Body */}
          <div class="flex-1 overflow-y-auto thin-scroll p-4">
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

          {/* Sticky Editor Footer */}
          <div class="shrink-0 px-4 py-2.5 border-t border-border bg-panel flex items-center justify-between gap-2">
            <button
              type="button"
              onClick={() => setConfig(reconcile(EMPTY_STUDIO_CONFIG))}
              class="text-xs text-ink-faint hover:text-ink transition"
            >
              重置默认配置
            </button>
            <button
              type="button"
              onClick={() => {
                setMobilePane("preview");
                void performRender();
              }}
              class="inline-flex items-center gap-1.5 px-4 py-1.5 rounded-lg bg-accent hover:bg-accent-hover text-white text-xs font-medium shadow-2xs transition cursor-pointer"
            >
              <SparklesIcon class="w-3.5 h-3.5" />
              <span>{loading() ? "渲染中..." : "立即刷新渲染"}</span>
            </button>
          </div>
        </aside>

        {/* Right Interactive Preview Stage */}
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
