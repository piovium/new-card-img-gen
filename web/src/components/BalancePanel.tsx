import { createMemo, createSignal, For, Show } from "solid-js";
import { getData } from "../lib/api";
import {
  assetsImageUrl,
  findAdjustmentQueryValues,
  isActionCard,
} from "../lib/cardHelpers";
import {
  ADJUSTMENT_SUBJECT_LABELS,
  ADJUSTMENT_TYPE_LABELS,
  COST_TYPE_OPTIONS,
} from "../lib/constants";
import type {
  AdjustmentData,
  AdjustmentRecord,
  AdjustmentSubject,
  AdjustmentType,
  AllRawData,
  Language,
} from "../lib/types";
import { CardPicker, type CardPickerItem } from "./CardPicker";
import { PlusIcon, SparklesIcon, TrashIcon } from "./Icons";

interface BalancePanelProps {
  adjustments: AdjustmentData[];
  data: AllRawData;
  language: Language;
  version: string;
  onChange: (next: AdjustmentData[]) => void;
  onPreviewBalance: () => void;
}

export const BalancePanel = (props: BalancePanelProps) => {
  const [selectedIdx, setSelectedIdx] = createSignal<number>(0);
  const [queryingRecord, setQueryingRecord] = createSignal<string | null>(null);

  const allCardItems = createMemo<CardPickerItem[]>(() => [
    ...props.data.characters.map((c) => ({
      id: c.id,
      name: c.name,
      englishName: c.englishName,
      subtitle: "角色",
      thumbUrl: c.cardFace ? assetsImageUrl(c.cardFace) : c.cardFaceUrl,
    })),
    ...props.data.entities.filter(isActionCard).map((e) => ({
      id: e.id,
      name: e.name,
      englishName: e.englishName,
      subtitle: "行动牌",
      thumbUrl: e.cardFace ? assetsImageUrl(e.cardFace) : e.cardFaceUrl,
    })),
  ]);

  const cardNames = createMemo(
    () =>
      new Map<number, string>([
        ...props.data.characters.map((c) => [c.id, c.name] as const),
        ...props.data.entities.map((e) => [e.id, e.name] as const),
      ]),
  );

  const subTargetItems = createMemo<CardPickerItem[]>(() => [
    ...props.data.characters.flatMap((c) => [
      { id: c.id, name: c.name, subtitle: "角色自身" },
      ...c.skills.map((s) => ({
        id: s.id,
        name: s.name,
        subtitle: `${c.name} · 技能`,
      })),
    ]),
    ...props.data.entities.flatMap((e) => [
      { id: e.id, name: e.name, subtitle: "行动牌/实体" },
      ...e.skills.map((s) => ({
        id: s.id,
        name: s.name,
        subtitle: `${e.name} · 技能`,
      })),
    ]),
  ]);

  const currentAdj = () => props.adjustments[selectedIdx()];

  const updateAdj = (
    idx: number,
    updater: (a: AdjustmentData) => AdjustmentData,
  ) => {
    const next = props.adjustments.map((item, i) =>
      i === idx ? updater(structuredClone(item)) : item,
    );
    props.onChange(next);
  };

  const addCard = () => {
    const next: AdjustmentData[] = [
      ...props.adjustments,
      { id: 1503, offset: 0, adjustment: [] },
    ];
    props.onChange(next);
    setSelectedIdx(next.length - 1);
  };

  const removeCard = (idx: number) => {
    const next = props.adjustments.filter((_, i) => i !== idx);
    props.onChange(next);
    setSelectedIdx(Math.max(0, Math.min(idx, next.length - 1)));
  };

  const sortCards = () => {
    const next = [...props.adjustments].sort(
      (a, b) => Number(a.id) - Number(b.id),
    );
    props.onChange(next);
  };

  const addRecord = (adjIdx: number) => {
    updateAdj(adjIdx, (adj) => ({
      ...adj,
      adjustment: [
        ...adj.adjustment,
        {
          id: adj.id,
          subject: "self",
          type: "effect",
          oldData: "",
          newData: "",
        },
      ],
    }));
  };

  const removeRecord = (adjIdx: number, recIdx: number) => {
    updateAdj(adjIdx, (adj) => ({
      ...adj,
      adjustment: adj.adjustment.filter((_, i) => i !== recIdx),
    }));
  };

  const updateRecord = (
    adjIdx: number,
    recIdx: number,
    patch: Partial<AdjustmentRecord>,
  ) => {
    updateAdj(adjIdx, (adj) => {
      adj.adjustment[recIdx] = { ...adj.adjustment[recIdx], ...patch };
      return adj;
    });
  };

  const autoFillRecord = async (adjIdx: number, recIdx: number) => {
    const rec = props.adjustments[adjIdx]?.adjustment[recIdx];
    if (!rec) return;
    const numericId = Number(rec.id);
    if (!Number.isFinite(numericId)) return;

    const key = `${adjIdx}:${recIdx}`;
    setQueryingRecord(key);
    try {
      const latestData =
        props.version !== "latest"
          ? await getData("latest", props.language)
          : props.data;
      const res = findAdjustmentQueryValues(
        props.data,
        latestData,
        numericId,
        rec.type,
      );
      updateRecord(adjIdx, recIdx, {
        ...(res.oldData !== undefined ? { oldData: res.oldData } : {}),
        ...(res.newData !== undefined ? { newData: res.newData } : {}),
      });
    } finally {
      setQueryingRecord(null);
    }
  };

  const subjectLabels = () => ADJUSTMENT_SUBJECT_LABELS[props.language];
  const typeLabels = () => ADJUSTMENT_TYPE_LABELS[props.language];

  return (
    <div class="space-y-4">
      <div class="rounded-[12px] bg-card border border-black/[0.06] shadow-[0_1px_2px_rgba(0,0,0,0.03)] p-3.5 space-y-3">
        <div class="flex items-center justify-between gap-2">
          <div class="text-[12px] font-medium text-label-secondary">
            调整卡牌 ({props.adjustments.length})
          </div>
          <div class="flex items-center gap-1.5">
            <button
              type="button"
              onClick={sortCards}
              class="px-2 py-1 rounded-[7px] bg-black/[0.05] hover:bg-black/[0.08] text-[12px] text-label-secondary hover:text-label transition cursor-pointer"
            >
              排序
            </button>
            <button
              type="button"
              onClick={props.onPreviewBalance}
              class="px-2.5 py-1 rounded-[7px] bg-apple-blue/10 hover:bg-apple-blue/15 text-apple-blue text-[12px] font-medium transition cursor-pointer"
            >
              预览总览
            </button>
            <button
              type="button"
              onClick={addCard}
              class="inline-flex items-center gap-1 px-2.5 py-1 rounded-[7px] bg-apple-blue hover:bg-apple-blue-hover text-white text-[12px] font-medium transition cursor-pointer"
            >
              <PlusIcon class="w-3.5 h-3.5" />
              <span>新增</span>
            </button>
          </div>
        </div>

        <Show
          when={props.adjustments.length > 0}
          fallback={
            <div class="py-6 text-center text-[12px] text-label-tertiary border border-dashed border-black/[0.1] rounded-[10px]">
              暂无调整条目，点击右上角「新增」开始制作对比图
            </div>
          }
        >
          <div class="flex flex-wrap gap-1.5">
            <For each={props.adjustments}>
              {(adj, idx) => {
                const name = () =>
                  cardNames().get(Number(adj.id)) || `ID ${adj.id}`;
                const active = () => selectedIdx() === idx();
                return (
                  <button
                    type="button"
                    onClick={() => setSelectedIdx(idx())}
                    class={`px-2.5 py-1 rounded-[8px] text-[12px] font-medium transition cursor-pointer ${
                      active()
                        ? "bg-apple-blue text-white shadow-2xs"
                        : "bg-sidebar text-label-secondary hover:text-label hover:bg-black/[0.06]"
                    }`}
                  >
                    {name()} ({adj.adjustment.length})
                  </button>
                );
              }}
            </For>
          </div>
        </Show>
      </div>

      <Show when={currentAdj()}>
        {(adj) => {
          const idx = () => selectedIdx();
          return (
            <div class="rounded-[12px] bg-card border border-black/[0.06] shadow-[0_1px_2px_rgba(0,0,0,0.03)] p-3.5 space-y-4">
              <div class="flex items-center justify-between gap-2 pb-2.5 border-b border-black/[0.06]">
                <div class="text-[14px] font-semibold text-label">
                  {cardNames().get(Number(adj().id)) || `卡牌 #${adj().id}`}
                </div>
                <button
                  type="button"
                  onClick={() => removeCard(idx())}
                  class="inline-flex items-center gap-1 px-2 py-1 rounded-[7px] text-[12px] text-apple-red hover:bg-apple-red/10 transition cursor-pointer"
                >
                  <TrashIcon class="w-3.5 h-3.5" />
                  <span>移除</span>
                </button>
              </div>

              <div class="space-y-3">
                <div>
                  <label class="text-[12px] text-label-secondary block mb-1">
                    卡牌选择
                  </label>
                  <div class="rounded-[10px] border border-black/[0.08] bg-sidebar/50">
                    <CardPicker
                      value={Number(adj().id) || 0}
                      items={allCardItems()}
                      onChange={(id) =>
                        updateAdj(idx(), (cur) => ({ ...cur, id }))
                      }
                    />
                  </div>
                </div>

                <div class="flex items-center justify-between gap-3">
                  <label class="text-[13px] text-label">立绘 Y 轴偏移</label>
                  <input
                    type="number"
                    value={adj().offset}
                    onInput={(e) =>
                      updateAdj(idx(), (cur) => ({
                        ...cur,
                        offset: Number(e.currentTarget.value) || 0,
                      }))
                    }
                    class="w-24 px-2.5 py-1.5 text-[13px] text-right apple-input"
                  />
                </div>
              </div>

              <div class="space-y-2.5 pt-2 border-t border-black/[0.06]">
                <div class="flex items-center justify-between">
                  <span class="text-[12px] font-medium text-label-secondary">
                    调整明细 ({adj().adjustment.length})
                  </span>
                  <button
                    type="button"
                    onClick={() => addRecord(idx())}
                    class="inline-flex items-center gap-1 px-2.5 py-1 rounded-[7px] bg-black/[0.05] hover:bg-black/[0.08] text-[12px] font-medium text-label transition cursor-pointer"
                  >
                    <PlusIcon class="w-3.5 h-3.5" />
                    <span>添加项</span>
                  </button>
                </div>

                <For each={adj().adjustment}>
                  {(rec, recIdx) => {
                    const key = () => `${idx()}:${recIdx()}`;
                    return (
                      <div class="rounded-[10px] border border-black/[0.06] bg-sidebar/60 p-3 space-y-2.5">
                        <div class="flex items-center justify-between gap-2">
                          <span class="text-[11px] font-mono text-label-tertiary">
                            #{recIdx() + 1}
                          </span>
                          <div class="flex items-center gap-1.5">
                            <button
                              type="button"
                              disabled={queryingRecord() === key()}
                              onClick={() => autoFillRecord(idx(), recIdx())}
                              class="inline-flex items-center gap-1 px-2 py-1 rounded-[6px] bg-apple-blue/10 text-apple-blue text-[11px] font-medium hover:bg-apple-blue/15 disabled:opacity-50 transition cursor-pointer"
                            >
                              <SparklesIcon class="w-3 h-3" />
                              <span>
                                {queryingRecord() === key()
                                  ? "查询中..."
                                  : "自动填入对比"}
                              </span>
                            </button>
                            <button
                              type="button"
                              onClick={() => removeRecord(idx(), recIdx())}
                              class="p-1 rounded text-label-tertiary hover:text-apple-red hover:bg-apple-red/10 transition cursor-pointer"
                              title="删除此项"
                            >
                              <TrashIcon class="w-3.5 h-3.5" />
                            </button>
                          </div>
                        </div>

                        <div class="grid grid-cols-2 gap-2">
                          <select
                            value={rec.subject}
                            onChange={(e) =>
                              updateRecord(idx(), recIdx(), {
                                subject: e.currentTarget
                                  .value as AdjustmentSubject,
                              })
                            }
                            class="w-full px-2.5 py-1.5 text-[12px] rounded-[8px] border border-black/[0.08] bg-white text-label"
                          >
                            <For each={Object.entries(subjectLabels())}>
                              {([k, label]) => (
                                <option value={k}>{label}</option>
                              )}
                            </For>
                          </select>
                          <select
                            value={rec.type}
                            onChange={(e) =>
                              updateRecord(idx(), recIdx(), {
                                type: e.currentTarget.value as AdjustmentType,
                              })
                            }
                            class="w-full px-2.5 py-1.5 text-[12px] rounded-[8px] border border-black/[0.08] bg-white text-label"
                          >
                            <For each={Object.entries(typeLabels())}>
                              {([k, label]) => (
                                <option value={k}>{label}</option>
                              )}
                            </For>
                          </select>
                        </div>

                        <div class="rounded-[10px] border border-black/[0.08] bg-white">
                          <CardPicker
                            value={Number(rec.id) || 0}
                            items={subTargetItems()}
                            placeholder="目标技能或状态 ID"
                            onChange={(id) =>
                              updateRecord(idx(), recIdx(), { id })
                            }
                          />
                        </div>

                        <div>
                          <label class="text-[11px] text-label-secondary block mb-1">
                            调整前 (Old)
                          </label>
                          <textarea
                            rows={2}
                            value={rec.oldData}
                            onInput={(e) =>
                              updateRecord(idx(), recIdx(), {
                                oldData: e.currentTarget.value,
                              })
                            }
                            class="w-full px-2.5 py-1.5 text-[12px] font-mono rounded-[8px] border border-black/[0.08] bg-white focus:outline-none focus:border-apple-blue"
                          />
                        </div>

                        <div>
                          <div class="flex items-center justify-between mb-1">
                            <label class="text-[11px] text-label-secondary">
                              调整后 (New)
                            </label>
                            <div class="flex flex-wrap gap-1">
                              <For each={COST_TYPE_OPTIONS.slice(0, 4)}>
                                {(opt) => (
                                  <button
                                    type="button"
                                    onClick={() =>
                                      updateRecord(idx(), recIdx(), {
                                        newData: rec.newData + opt.sprite,
                                      })
                                    }
                                    class="px-1.5 py-0.5 text-[10px] rounded-[5px] bg-white border border-black/[0.08] hover:bg-black/[0.04] text-label-secondary cursor-pointer"
                                  >
                                    +{opt.label}
                                  </button>
                                )}
                              </For>
                            </div>
                          </div>
                          <textarea
                            rows={2}
                            value={rec.newData}
                            onInput={(e) =>
                              updateRecord(idx(), recIdx(), {
                                newData: e.currentTarget.value,
                              })
                            }
                            class="w-full px-2.5 py-1.5 text-[12px] font-mono rounded-[8px] border border-black/[0.08] bg-white focus:outline-none focus:border-apple-blue"
                          />
                        </div>
                      </div>
                    );
                  }}
                </For>
              </div>
            </div>
          );
        }}
      </Show>
    </div>
  );
};
