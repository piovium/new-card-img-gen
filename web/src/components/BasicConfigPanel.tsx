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

const AppleSwitchRow = (props: {
  label: string;
  desc?: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}) => (
  <label class="min-h-[44px] flex items-center justify-between gap-3 px-3.5 py-2 cursor-pointer select-none">
    <div class="min-w-0">
      <div class="text-[14px] text-label leading-snug">{props.label}</div>
      <Show when={props.desc}>
        <div class="text-[11px] text-label-tertiary leading-tight mt-0.5">
          {props.desc}
        </div>
      </Show>
    </div>
    <button
      type="button"
      role="switch"
      aria-checked={props.checked}
      onClick={() => props.onChange(!props.checked)}
      class={`relative inline-flex h-[26px] w-[42px] shrink-0 items-center rounded-full p-[2px] transition-colors duration-200 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-apple-blue/40 cursor-pointer ${
        props.checked ? "bg-apple-green" : "bg-[#e5e5ea]"
      }`}
    >
      <span
        class={`pointer-events-none inline-block h-[22px] w-[22px] transform rounded-full bg-white shadow-[0_1px_3px_rgba(0,0,0,0.22)] transition-transform duration-200 ${
          props.checked ? "translate-x-[16px]" : "translate-x-0"
        }`}
      />
    </button>
  </label>
);

const SectionHeader = (props: { title: string }) => (
  <div class="px-3 mb-1.5 text-[12px] font-medium text-label-secondary">
    {props.title}
  </div>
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
    <div class="space-y-5">
      {/* 1. Target Card Section */}
      <div>
        <SectionHeader title="目标卡牌" />
        <div class="rounded-[12px] bg-card border border-black/[0.06] shadow-[0_1px_2px_rgba(0,0,0,0.03)]">
          <Show when={props.general.mode === "character"}>
            <CardPicker
              value={props.general.characterId}
              items={characterItems()}
              placeholder="选择角色或输入 ID"
              onChange={(id) => props.onUpdateGeneral("characterId", id)}
            />
          </Show>

          <Show when={props.general.mode === "singleActionCard"}>
            <CardPicker
              value={props.general.actionCardId}
              items={actionCardItems()}
              placeholder="选择行动牌或输入 ID"
              onChange={(id) => props.onUpdateGeneral("actionCardId", id)}
            />
          </Show>

          <Show when={props.general.mode === "versionedActionCards"}>
            <div class="divide-y divide-black/[0.06]">
              <AppleSwitchRow
                label="包含天赋牌"
                checked={props.general.includeTalent}
                onChange={(v) => props.onUpdateGeneral("includeTalent", v)}
              />
              <Show
                when={props.general.version.startsWith("v")}
                fallback={
                  <div class="px-3.5 py-3 text-[12px] text-[#b25000] bg-[#fff9f0] rounded-b-[12px]">
                    请在顶部将版本切换为具体版本号（如 v5.x.0），以筛选该版本新增行动牌。
                  </div>
                }
              >
                <div class="p-3 space-y-2">
                  <div class="flex items-center justify-between text-[12px] text-label-secondary">
                    <span>共 {versionedCards().length} 张新增行动牌</span>
                    <div class="flex gap-3">
                      <button
                        type="button"
                        onClick={() => setAllVersioned(true)}
                        class="text-apple-blue hover:underline cursor-pointer"
                      >
                        全选
                      </button>
                      <button
                        type="button"
                        onClick={() => setAllVersioned(false)}
                        class="text-label-secondary hover:underline cursor-pointer"
                      >
                        清空
                      </button>
                    </div>
                  </div>
                  <div class="max-h-56 overflow-y-auto thin-scroll rounded-[8px] border border-black/[0.06] divide-y divide-black/[0.05]">
                    <For
                      each={versionedCards()}
                      fallback={
                        <div class="p-4 text-center text-[12px] text-label-tertiary">
                          该版本暂无匹配行动牌
                        </div>
                      }
                    >
                      {(ac, idx) => (
                        <label class="min-h-[38px] flex items-center gap-2.5 px-3 py-1.5 hover:bg-black/[0.02] cursor-pointer text-[13px]">
                          <input
                            type="checkbox"
                            checked={isSelectedAt(idx())}
                            onChange={() => toggleVersionedCard(idx())}
                            class="accent-apple-blue rounded"
                          />
                          <span class="flex-1 truncate text-label">
                            {ac.name}
                          </span>
                          <span class="text-[11px] font-mono text-label-tertiary">
                            #{ac.id}
                          </span>
                        </label>
                      )}
                    </For>
                  </div>
                </div>
              </Show>
            </div>
          </Show>

          <Show when={props.general.mode === "balanceAdjustment"}>
            <div class="min-h-[52px] flex items-center justify-between gap-3 px-3.5 py-2.5">
              <div class="text-[13px] text-label-secondary">
                在「平衡调整」标签页编辑对照条目
              </div>
              <button
                type="button"
                onClick={() => props.onOpenTab("balance")}
                class="px-3 py-1 rounded-full bg-apple-blue text-white text-[12px] font-medium shrink-0 hover:bg-apple-blue-hover transition cursor-pointer"
              >
                去编辑
              </button>
            </div>
          </Show>
        </div>
      </div>

      {/* 2. Appearance & Options */}
      <div>
        <SectionHeader title="外观与排版" />
        <div class="rounded-[12px] bg-card border border-black/[0.06] shadow-[0_1px_2px_rgba(0,0,0,0.03)] divide-y divide-black/[0.06]">
          <CardbackPicker
            value={props.general.cardbackImage}
            onChange={(val) => props.onUpdateGeneral("cardbackImage", val)}
          />
          <AppleSwitchRow
            label="显示卡牌 ID"
            checked={props.general.displayId}
            onChange={(v) => props.onUpdateGeneral("displayId", v)}
          />
          <Show when={props.general.mode === "character"}>
            <AppleSwitchRow
              label="显示角色故事"
              checked={props.general.displayStory}
              onChange={(v) => props.onUpdateGeneral("displayStory", v)}
            />
          </Show>
          <AppleSwitchRow
            label="镜像行动牌交错方向"
            desc="翻转衍生物与关联行动牌的左右排序"
            checked={props.general.mirroredLayout}
            onChange={(v) => props.onUpdateGeneral("mirroredLayout", v)}
          />
          <AppleSwitchRow
            label="调试实现代码"
            desc="附带技能与实体逻辑脚本区块"
            checked={props.general.debug}
            onChange={(v) => props.onUpdateGeneral("debug", v)}
          />
        </div>
      </div>

      {/* 3. Attribution & Watermark */}
      <div>
        <SectionHeader title="署名与水印" />
        <div class="rounded-[12px] bg-card border border-black/[0.06] shadow-[0_1px_2px_rgba(0,0,0,0.03)] divide-y divide-black/[0.06]">
          <div class="min-h-[44px] flex items-center justify-between gap-3 px-3.5 py-2">
            <label
              class="text-[14px] text-label shrink-0"
              for="cfg-author"
            >
              左下署名
            </label>
            <input
              id="cfg-author"
              type="text"
              value={props.general.authorName}
              onInput={(e) =>
                props.onUpdateGeneral("authorName", e.currentTarget.value)
              }
              placeholder="留空则显示版本水印"
              class="w-52 px-2.5 py-1.5 text-[13px] text-right apple-input"
            />
          </div>

          <div class="min-h-[44px] flex items-center justify-between gap-3 px-3.5 py-2">
            <label
              class="text-[14px] text-label shrink-0"
              for="cfg-watermark"
            >
              背景水印
            </label>
            <input
              id="cfg-watermark"
              type="text"
              value={props.general.watermarkText}
              onInput={(e) =>
                props.onUpdateGeneral("watermarkText", e.currentTarget.value)
              }
              placeholder="可选斜向水印文本"
              class="w-52 px-2.5 py-1.5 text-[13px] text-right apple-input"
            />
          </div>

          <div class="p-3.5 space-y-2.5">
            <div class="flex items-center justify-between">
              <span class="text-[14px] text-label">右下角标图</span>
              <div class="flex items-center gap-1.5">
                <button
                  type="button"
                  onClick={() => fileInputEl.click()}
                  class="inline-flex items-center gap-1 px-2.5 py-1 rounded-[7px] bg-black/[0.05] hover:bg-black/[0.08] text-[12px] font-medium text-label transition cursor-pointer"
                >
                  <UploadIcon class="w-3.5 h-3.5 text-label-secondary" />
                  <span>上传</span>
                </button>
                <button
                  type="button"
                  onClick={() =>
                    props.onUpdateGeneral(
                      "authorImageUrl",
                      `${BASE_URL}vite.svg`,
                    )
                  }
                  class="p-1.5 rounded-[7px] bg-black/[0.05] hover:bg-black/[0.08] text-label-secondary transition cursor-pointer"
                  title="恢复默认"
                >
                  <RotateCcwIcon class="w-3.5 h-3.5" />
                </button>
              </div>
            </div>
            <div class="flex items-center gap-2.5">
              <div class="w-9 h-9 rounded-[8px] border border-black/[0.08] bg-sidebar flex items-center justify-center overflow-hidden shrink-0">
                <Show
                  when={props.general.authorImageUrl}
                  fallback={
                    <span class="text-[10px] text-label-tertiary">无</span>
                  }
                >
                  {(url) => (
                    <img
                      src={url()}
                      alt=""
                      class="max-w-full max-h-full object-contain"
                    />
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
                class="flex-1 px-2.5 py-1.5 text-[12px] font-mono apple-input"
              />
            </div>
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
