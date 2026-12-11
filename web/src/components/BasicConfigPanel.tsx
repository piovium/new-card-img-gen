import { createMemo, For, Show } from "solid-js";
import { assetsImageUrl, getVersionedActionCards, isActionCard } from "../lib/cardHelpers";
import { BASE_URL, TYPE_TAG_TEXT_MAP } from "../lib/constants";
import type { AllRawData, GeneralConfig, NewItemsState } from "../lib/types";
import { CardPicker, type CardPickerItem } from "./CardPicker";
import { CardbackPicker } from "./CardbackPicker";
import { RotateCcwIcon, UploadIcon } from "./Icons";

interface BasicConfigPanelProps {
  general: GeneralConfig;
  versionedSelection: boolean[];
  data: AllRawData;
  newItems: NewItemsState;
  onUpdateGeneral: <K extends keyof GeneralConfig>(
    key: K,
    val: GeneralConfig[K],
  ) => void;
  onSetVersionedSelection: (sel: boolean[]) => void;
  onOpenTab: (tab: "basic" | "balance" | "diy") => void;
}

const ToggleRow = (props: {
  label: string;
  desc?: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}) => (
  <label class="flex items-center justify-between gap-3 py-1.5 cursor-pointer select-none">
    <div>
      <div class="text-sm font-medium text-ink">{props.label}</div>
      <Show when={props.desc}>
        <div class="text-xs text-ink-faint">{props.desc}</div>
      </Show>
    </div>
    <button
      type="button"
      role="switch"
      aria-checked={props.checked}
      onClick={() => props.onChange(!props.checked)}
      class={`relative inline-flex h-5 w-9 shrink-0 rounded-full border-2 border-transparent transition-colors ${
        props.checked ? "bg-accent" : "bg-border-strong"
      }`}
    >
      <span
        class={`pointer-events-none inline-block h-4 w-4 transform rounded-full bg-white shadow-xs transition ${
          props.checked ? "translate-x-4" : "translate-x-0"
        }`}
      />
    </button>
  </label>
);

export const BasicConfigPanel = (props: BasicConfigPanelProps) => {
  const tagMap = () => TYPE_TAG_TEXT_MAP[props.general.language];

  const characterItems = createMemo<CardPickerItem[]>(() => {
    const diyIds = new Set(props.newItems.characters.map((c) => c.id));
    return props.data.characters.map((ch) => {
      const elemTag = ch.tags.find((t) => t.startsWith("GCG_TAG_ELEMENT_"));
      const weaponTag = ch.tags.find((t) => t.startsWith("GCG_TAG_WEAPON_"));
      const subParts = [
        elemTag ? tagMap()[elemTag] || elemTag : "",
        weaponTag ? tagMap()[weaponTag] || weaponTag : "",
      ].filter(Boolean);
      return {
        id: ch.id,
        name: ch.name,
        englishName: ch.englishName,
        subtitle: subParts.join(" · ") || undefined,
        thumbUrl: ch.cardFace
          ? assetsImageUrl(ch.cardFace)
          : ch.cardFaceUrl || undefined,
        isDiy: diyIds.has(ch.id),
      };
    });
  });

  const actionCardItems = createMemo<CardPickerItem[]>(() => {
    const diyIds = new Set(props.newItems.entities.map((e) => e.id));
    return props.data.entities.filter(isActionCard).map((ac) => {
      const typeLabel = tagMap()[ac.type] || ac.type;
      return {
        id: ac.id,
        name: ac.name,
        englishName: ac.englishName,
        subtitle: typeLabel,
        thumbUrl: ac.cardFace
          ? assetsImageUrl(ac.cardFace)
          : ac.cardFaceUrl || undefined,
        isDiy: diyIds.has(ac.id),
      };
    });
  });

  const versionedCards = createMemo(() => {
    if (!props.general.version.startsWith("v")) return [];
    return getVersionedActionCards(
      props.data.entities,
      props.general.version,
      props.general.includeTalent,
    );
  });

  const isSelectedAt = (idx: number) =>
    props.versionedSelection[idx] ?? true;

  const toggleVersionedCard = (idx: number) => {
    const list = versionedCards();
    const next = list.map((_, i) => isSelectedAt(i));
    next[idx] = !next[idx];
    props.onSetVersionedSelection(next);
  };

  const setAllVersioned = (val: boolean) => {
    props.onSetVersionedSelection(versionedCards().map(() => val));
  };

  let fileInputEl!: HTMLInputElement;
  const handleUploadLogo = (e: Event) => {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === "string") {
        props.onUpdateGeneral("authorImageUrl", reader.result);
      }
      input.value = "";
    };
    reader.readAsDataURL(file);
  };

  return (
    <div class="space-y-4">
      {/* 1. Target Card Section */}
      <div class="rounded-xl border border-border bg-panel p-4 shadow-2xs space-y-3">
        <div class="text-xs font-semibold uppercase tracking-wider text-ink-muted">
          目标卡牌
        </div>

        <Show when={props.general.mode === "character"}>
          <div class="space-y-1.5">
            <label class="text-xs font-medium text-ink-muted block">
              选择角色（支持中英文搜索或输入 ID）
            </label>
            <CardPicker
              value={props.general.characterId}
              items={characterItems()}
              placeholder="输入角色 ID"
              onChange={(id) => props.onUpdateGeneral("characterId", id)}
            />
          </div>
        </Show>

        <Show when={props.general.mode === "singleActionCard"}>
          <div class="space-y-1.5">
            <label class="text-xs font-medium text-ink-muted block">
              选择行动卡（支持中英文搜索或输入 ID）
            </label>
            <CardPicker
              value={props.general.actionCardId}
              items={actionCardItems()}
              placeholder="输入行动牌 ID"
              onChange={(id) => props.onUpdateGeneral("actionCardId", id)}
            />
          </div>
        </Show>

        <Show when={props.general.mode === "versionedActionCards"}>
          <div class="space-y-2.5">
            <ToggleRow
              label="包含天赋牌"
              checked={props.general.includeTalent}
              onChange={(v) => props.onUpdateGeneral("includeTalent", v)}
            />
            <Show
              when={props.general.version.startsWith("v")}
              fallback={
                <div class="rounded-lg bg-amber-50 border border-amber-200 px-3 py-2 text-xs text-amber-800">
                  请在顶部将版本切换为具体版本号（如 v5.x.0），即可筛选该版本新增行动牌。
                </div>
              }
            >
              <div class="flex items-center justify-between text-xs text-ink-muted">
                <span>共 {versionedCards().length} 张新增行动牌</span>
                <div class="flex gap-2">
                  <button
                    type="button"
                    onClick={() => setAllVersioned(true)}
                    class="text-accent hover:underline"
                  >
                    全选
                  </button>
                  <button
                    type="button"
                    onClick={() => setAllVersioned(false)}
                    class="text-ink-muted hover:underline"
                  >
                    清空
                  </button>
                </div>
              </div>
              <div class="max-h-56 overflow-y-auto thin-scroll rounded-lg border border-border divide-y divide-border/60">
                <For
                  each={versionedCards()}
                  fallback={
                    <div class="p-4 text-center text-xs text-ink-faint">
                      该版本暂无匹配行动牌
                    </div>
                  }
                >
                  {(ac, idx) => (
                    <label class="flex items-center gap-2.5 px-3 py-2 hover:bg-panel-subtle cursor-pointer text-sm">
                      <input
                        type="checkbox"
                        checked={isSelectedAt(idx())}
                        onChange={() => toggleVersionedCard(idx())}
                        class="accent-accent rounded"
                      />
                      <span class="flex-1 truncate text-ink">{ac.name}</span>
                      <span class="text-xs font-mono text-ink-faint">
                        #{ac.id}
                      </span>
                    </label>
                  )}
                </For>
              </div>
            </Show>
          </div>
        </Show>

        <Show when={props.general.mode === "balanceAdjustment"}>
          <div class="flex items-center justify-between gap-2 rounded-lg bg-panel-subtle border border-border px-3 py-2.5">
            <div class="text-xs text-ink-muted">
              当前处于平衡性调整总览模式，调整条目可在「平衡性调整」标签页编辑。
            </div>
            <button
              type="button"
              onClick={() => props.onOpenTab("balance")}
              class="px-2.5 py-1 rounded-md bg-accent text-white text-xs font-medium shrink-0 hover:bg-accent-hover transition"
            >
              去编辑
            </button>
          </div>
        </Show>
      </div>

      {/* 2. Appearance & Options */}
      <div class="rounded-xl border border-border bg-panel p-4 shadow-2xs space-y-3">
        <div class="text-xs font-semibold uppercase tracking-wider text-ink-muted">
          外观与排版
        </div>

        <div class="space-y-1.5">
          <label class="text-xs font-medium text-ink-muted block">卡背款式</label>
          <CardbackPicker
            value={props.general.cardbackImage}
            onChange={(val) => props.onUpdateGeneral("cardbackImage", val)}
          />
        </div>

        <div class="pt-1 divide-y divide-border/60">
          <ToggleRow
            label="显示卡牌 ID"
            checked={props.general.displayId}
            onChange={(v) => props.onUpdateGeneral("displayId", v)}
          />
          <Show when={props.general.mode === "character"}>
            <ToggleRow
              label="显示角色故事"
              checked={props.general.displayStory}
              onChange={(v) => props.onUpdateGeneral("displayStory", v)}
            />
          </Show>
          <ToggleRow
            label="镜像行动牌交错方向"
            desc="翻转衍生物 / 衍生行动牌的左右排列顺序"
            checked={props.general.mirroredLayout}
            onChange={(v) => props.onUpdateGeneral("mirroredLayout", v)}
          />
          <ToggleRow
            label="调试模式 (显示实现代码)"
            desc="拉取并附带技能 / 实体脚本逻辑区块"
            checked={props.general.debug}
            onChange={(v) => props.onUpdateGeneral("debug", v)}
          />
        </div>
      </div>

      {/* 3. Attribution & Watermark */}
      <div class="rounded-xl border border-border bg-panel p-4 shadow-2xs space-y-3">
        <div class="text-xs font-semibold uppercase tracking-wider text-ink-muted">
          署名与水印
        </div>

        <div class="space-y-1">
          <label class="text-xs font-medium text-ink-muted block" for="cfg-author">
            左下角署名文字
          </label>
          <input
            id="cfg-author"
            type="text"
            value={props.general.authorName}
            onInput={(e) =>
              props.onUpdateGeneral("authorName", e.currentTarget.value)
            }
            placeholder="留空则默认显示版本与语言水印"
            class="w-full px-3 py-1.5 text-sm rounded-lg border border-border bg-panel-subtle/50 text-ink focus:outline-none focus:border-accent"
          />
        </div>

        <div class="space-y-1">
          <label class="text-xs font-medium text-ink-muted block" for="cfg-watermark">
            斜向背景水印文本
          </label>
          <input
            id="cfg-watermark"
            type="text"
            value={props.general.watermarkText}
            onInput={(e) =>
              props.onUpdateGeneral("watermarkText", e.currentTarget.value)
            }
            placeholder="可选，如 测试预览 / 请勿外传"
            class="w-full px-3 py-1.5 text-sm rounded-lg border border-border bg-panel-subtle/50 text-ink focus:outline-none focus:border-accent"
          />
        </div>

        <div class="space-y-1.5">
          <label class="text-xs font-medium text-ink-muted block">
            右下角标图（支持 URL 或本地图片上传）
          </label>
          <div class="flex items-center gap-2">
            <div class="w-10 h-10 rounded-lg border border-border bg-panel-subtle flex items-center justify-center overflow-hidden shrink-0">
              <Show
                when={props.general.authorImageUrl}
                fallback={<span class="text-[10px] text-ink-faint">无</span>}
              >
                {(url) => (
                  <img src={url()} alt="" class="max-w-full max-h-full object-contain" />
                )}
              </Show>
            </div>
            <input
              type="text"
              value={props.general.authorImageUrl}
              onInput={(e) =>
                props.onUpdateGeneral("authorImageUrl", e.currentTarget.value)
              }
              placeholder="图片 URL 或 Data URI"
              class="flex-1 px-2.5 py-1.5 text-xs font-mono rounded-lg border border-border bg-panel-subtle/50 text-ink focus:outline-none focus:border-accent"
            />
            <button
              type="button"
              onClick={() => fileInputEl.click()}
              class="inline-flex items-center gap-1 px-2.5 py-1.5 rounded-lg border border-border bg-panel hover:bg-panel-subtle text-xs text-ink shrink-0"
              title="上传本地图片"
            >
              <UploadIcon class="w-3.5 h-3.5" />
              <span>上传</span>
            </button>
            <button
              type="button"
              onClick={() =>
                props.onUpdateGeneral("authorImageUrl", `${BASE_URL}vite.svg`)
              }
              class="p-1.5 rounded-lg border border-border bg-panel hover:bg-panel-subtle text-ink-muted shrink-0"
              title="恢复默认图标"
            >
              <RotateCcwIcon class="w-3.5 h-3.5" />
            </button>
            <input
              ref={fileInputEl}
              type="file"
              accept="image/*"
              class="hidden"
              onChange={handleUploadLogo}
            />
          </div>
        </div>
      </div>
    </div>
  );
};
