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

  const updateAdj = (idx: number, updater: (a: AdjustmentData) => AdjustmentData) => {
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
      <div class="rounded-xl border border-border bg-panel p-4 shadow-2xs space-y-3">
        <div class="flex items-center justify-between gap-2">
          <div class="text-xs font-semibold uppercase tracking-wider text-ink-muted">
            调整卡牌列表 ({props.adjustments.length})
          </div>
          <div class="flex items-center gap-1.5">
            <button
              type="button"
              onClick={sortCards}
              class="px-2 py-1 rounded-md border border-border text-xs text-ink-muted hover:text-ink hover:bg-panel-subtle"
            >
              按 ID 排序
            </button>
            <button
              type="button"
              onClick={props.onPreviewBalance}
              class="px-2.5 py-1 rounded-md bg-accent-soft text-accent text-xs font-medium hover:bg-amber-100"
            >
              切换至总览预览
            </button>
            <button
              type="button"
              onClick={addCard}
              class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md bg-accent text-white text-xs font-medium hover:bg-accent-hover"
            >
              <PlusIcon class="w-3.5 h-3.5" />
              <span>新增卡牌</span>
            </button>
          </div>
        </div>

        <Show
          when={props.adjustments.length > 0}
          fallback={
            <div class="py-6 text-center text-xs text-ink-faint border border-dashed border-border rounded-lg">
              暂无平衡性调整条目，点击右上角「新增卡牌」开始制作对比图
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
                    class={`px-2.5 py-1 rounded-lg border text-xs font-medium transition ${
                      active()
                        ? "border-accent bg-accent-soft text-ink"
                        : "border-border bg-panel-subtle text-ink-muted hover:text-ink"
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
            <div class="rounded-xl border border-border bg-panel p-4 shadow-2xs space-y-4">
              <div class="flex items-center justify-between gap-2 pb-2 border-b border-border/70">
                <div class="text-sm font-semibold text-ink">
                  {cardNames().get(Number(adj().id)) || `卡牌 #${adj().id}`}
                </div>
                <button
                  type="button"
                  onClick={() => removeCard(idx())}
                  class="inline-flex items-center gap-1 px-2 py-1 rounded-md text-xs text-red-600 hover:bg-red-50"
                >
                  <TrashIcon class="w-3.5 h-3.5" />
                  <span>移除该卡</span>
                </button>
              </div>

              <div class="grid grid-cols-[1fr_92px] gap-3">
                <div class="space-y-1">
                  <label class="text-xs font-medium text-ink-muted block">
                    卡牌 ID / 选择卡牌
                  </label>
                  <CardPicker
                    value={Number(adj().id) || 0}
                    items={allCardItems()}
                    onChange={(id) =>
                      updateAdj(idx(), (cur) => ({ ...cur, id }))
                    }
                  />
                </div>
                <div class="space-y-1">
                  <label class="text-xs font-medium text-ink-muted block">
                    立绘 Y 偏移
                  </label>
                  <input
                    type="number"
                    value={adj().offset}
                    onInput={(e) =>
                      updateAdj(idx(), (cur) => ({
                        ...cur,
                        offset: Number(e.currentTarget.value) || 0,
                      }))
                    }
                    class="w-full px-2.5 py-2 text-sm rounded-lg border border-border bg-panel-subtle/50 text-ink focus:outline-none focus:border-accent"
                  />
                </div>
              </div>

              {/* Adjustment records */}
              <div class="space-y-3">
                <div class="flex items-center justify-between">
                  <span class="text-xs font-semibold uppercase tracking-wider text-ink-muted">
                    调整项 ({adj().adjustment.length})
                  </span>
                  <button
                    type="button"
                    onClick={() => addRecord(idx())}
                    class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md border border-border text-xs font-medium text-ink hover:bg-panel-subtle"
                  >
                    <PlusIcon class="w-3.5 h-3.5" />
                    <span>添加调整项</span>
                  </button>
                </div>

                <For each={adj().adjustment}>
                  {(rec, recIdx) => {
                    const key = () => `${idx()}:${recIdx()}`;
                    return (
                      <div class="rounded-lg border border-border bg-panel-subtle/60 p-3 space-y-2.5">
                        <div class="flex items-center justify-between gap-2">
                          <span class="text-xs font-mono text-ink-muted">
                            调整 #{recIdx() + 1}
                          </span>
                          <div class="flex items-center gap-1.5">
                            <button
                              type="button"
                              disabled={queryingRecord() === key()}
                              onClick={() => autoFillRecord(idx(), recIdx())}
                              class="inline-flex items-center gap-1 px-2 py-1 rounded bg-accent-soft text-accent text-xs font-medium hover:bg-amber-100 disabled:opacity-50"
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
                              class="p-1 rounded text-ink-muted hover:text-red-600 hover:bg-red-50"
                              title="删除此项"
                            >
                              <TrashIcon class="w-3.5 h-3.5" />
                            </button>
                          </div>
                        </div>

                        <div class="grid grid-cols-2 gap-2">
                          <div>
                            <label class="text-[11px] text-ink-muted block mb-1">
                              调整对象
                            </label>
                            <select
                              value={rec.subject}
                              onChange={(e) =>
                                updateRecord(idx(), recIdx(), {
                                  subject: e.currentTarget
                                    .value as AdjustmentSubject,
                                })
                              }
                              class="w-full px-2 py-1.5 text-xs rounded-md border border-border bg-panel text-ink"
                            >
                              <For each={Object.entries(subjectLabels())}>
                                {([k, label]) => (
                                  <option value={k}>{label}</option>
                                )}
                              </For>
                            </select>
                          </div>
                          <div>
                            <label class="text-[11px] text-ink-muted block mb-1">
                              调整类别
                            </label>
                            <select
                              value={rec.type}
                              onChange={(e) =>
                                updateRecord(idx(), recIdx(), {
                                  type: e.currentTarget.value as AdjustmentType,
                                })
                              }
                              class="w-full px-2 py-1.5 text-xs rounded-md border border-border bg-panel text-ink"
                            >
                              <For each={Object.entries(typeLabels())}>
                                {([k, label]) => (
                                  <option value={k}>{label}</option>
                                )}
                              </For>
                            </select>
                          </div>
                        </div>

                        <div>
                          <label class="text-[11px] text-ink-muted block mb-1">
                            目标条目 ID（技能 / 状态 ID，用于自动填入）
                          </label>
                          <CardPicker
                            value={Number(rec.id) || 0}
                            items={subTargetItems()}
                            onChange={(id) => updateRecord(idx(), recIdx(), { id })}
                          />
                        </div>

                        <div>
                          <label class="text-[11px] text-ink-muted block mb-1">
                            旧文本 / 旧数值
                          </label>
                          <textarea
                            rows={2}
                            value={rec.oldData}
                            onInput={(e) =>
                              updateRecord(idx(), recIdx(), {
                                oldData: e.currentTarget.value,
                              })
                            }
                            class="w-full px-2.5 py-1.5 text-xs font-mono rounded-md border border-border bg-panel text-ink focus:outline-none focus:border-accent"
                          />
                        </div>

                        <div>
                          <div class="flex items-center justify-between mb-1">
                            <label class="text-[11px] text-ink-muted">
                              新文本 / 新数值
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
                                    class="px-1.5 py-0.5 text-[10px] rounded border border-border bg-panel hover:bg-panel-subtle text-ink-muted"
                                    title={`插入 ${opt.label}`}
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
                            class="w-full px-2.5 py-1.5 text-xs font-mono rounded-md border border-border bg-panel text-ink focus:outline-none focus:border-accent"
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
