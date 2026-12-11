import { createSignal, For, Show } from "solid-js";
import {
  ACTION_CARD_TAG_KEYS,
  COST_TYPE_OPTIONS,
  ELEMENT_TAG_KEYS,
  ENTITY_TYPE_KEYS,
  FACTION_AND_OTHER_TAG_KEYS,
  SKILL_TYPE_KEYS,
  TYPE_TAG_TEXT_MAP,
  WEAPON_TAG_KEYS,
} from "../lib/constants";
import type {
  Language,
  NewCharacterData,
  NewEntityData,
  NewItemsState,
  NewKeywordData,
  NewSkillData,
  PlayCost,
} from "../lib/types";
import { PlusIcon, SparklesIcon, TrashIcon, UploadIcon } from "./Icons";

interface DiyEditorPanelProps {
  newItems: NewItemsState;
  language: Language;
  onChange: (next: NewItemsState) => void;
  onPreviewCharacter: (id: number) => void;
  onPreviewActionCard: (id: number) => void;
}

type DiyCategory = "character" | "entity" | "keyword";

const CostListEditor = (props: {
  costs: PlayCost[];
  onChange: (next: PlayCost[]) => void;
}) => (
  <div class="space-y-1.5">
    <div class="flex items-center justify-between">
      <span class="text-xs font-medium text-ink-muted">费用</span>
      <button
        type="button"
        onClick={() =>
          props.onChange([
            ...props.costs,
            { type: "GCG_COST_DICE_SAME", count: 1 },
          ])
        }
        class="text-xs text-accent hover:underline"
      >
        + 添加费用
      </button>
    </div>
    <For each={props.costs}>
      {(c, idx) => (
        <div class="flex items-center gap-1.5">
          <select
            value={c.type}
            onChange={(e) => {
              const next = props.costs.map((item, i) =>
                i === idx() ? { ...item, type: e.currentTarget.value } : item,
              );
              props.onChange(next);
            }}
            class="flex-1 px-2 py-1 text-xs rounded-md border border-border bg-panel text-ink"
          >
            <For each={COST_TYPE_OPTIONS}>
              {(opt) => <option value={opt.value}>{opt.label}</option>}
            </For>
          </select>
          <input
            type="number"
            min="0"
            max="20"
            value={c.count}
            onInput={(e) => {
              const next = props.costs.map((item, i) =>
                i === idx()
                  ? { ...item, count: Number(e.currentTarget.value) || 0 }
                  : item,
              );
              props.onChange(next);
            }}
            class="w-16 px-2 py-1 text-xs rounded-md border border-border bg-panel text-ink"
          />
          <button
            type="button"
            onClick={() =>
              props.onChange(props.costs.filter((_, i) => i !== idx()))
            }
            class="p-1 text-ink-muted hover:text-red-600"
          >
            <TrashIcon class="w-3.5 h-3.5" />
          </button>
        </div>
      )}
    </For>
  </div>
);

const FileImageUploadBtn = (props: {
  onLoaded: (dataUri: string) => void;
  label?: string;
}) => {
  let el!: HTMLInputElement;
  return (
    <>
      <button
        type="button"
        onClick={() => el.click()}
        class="inline-flex items-center gap-1 px-2 py-1 rounded-md border border-border bg-panel hover:bg-panel-subtle text-xs text-ink shrink-0"
      >
        <UploadIcon class="w-3 h-3" />
        <span>{props.label || "上传"}</span>
      </button>
      <input
        ref={el}
        type="file"
        accept="image/*"
        class="hidden"
        onChange={(e) => {
          const f = (e.currentTarget as HTMLInputElement).files?.[0];
          if (!f) return;
          const r = new FileReader();
          r.onload = () => {
            if (typeof r.result === "string") props.onLoaded(r.result);
          };
          r.readAsDataURL(f);
        }}
      />
    </>
  );
};

export const DiyEditorPanel = (props: DiyEditorPanelProps) => {
  const [category, setCategory] = createSignal<DiyCategory>("character");
  const [selectedCharIdx, setSelectedCharIdx] = createSignal(0);
  const [selectedEntIdx, setSelectedEntIdx] = createSignal(0);
  const [selectedKwIdx, setSelectedKwIdx] = createSignal(0);

  const tagText = () => TYPE_TAG_TEXT_MAP[props.language];

  const updateChars = (fn: (list: NewCharacterData[]) => NewCharacterData[]) => {
    props.onChange({
      ...props.newItems,
      characters: fn(structuredClone(props.newItems.characters)),
    });
  };
  const updateEnts = (fn: (list: NewEntityData[]) => NewEntityData[]) => {
    props.onChange({
      ...props.newItems,
      entities: fn(structuredClone(props.newItems.entities)),
    });
  };
  const updateKws = (fn: (list: NewKeywordData[]) => NewKeywordData[]) => {
    props.onChange({
      ...props.newItems,
      keywords: fn(structuredClone(props.newItems.keywords)),
    });
  };

  const addCharacter = () => {
    const id =
      Math.max(9500, ...props.newItems.characters.map((c) => c.id)) + 1;
    updateChars((list) => [
      ...list,
      {
        id,
        name: `自定义角色 ${id}`,
        hp: 10,
        maxEnergy: 2,
        elementTag: "GCG_TAG_ELEMENT_ANEMO",
        weaponTag: "GCG_TAG_WEAPON_BOW",
        tags: [],
        storyText: "",
        cardFaceUrl: "",
        skills: [
          {
            id: id * 10 + 1,
            type: "GCG_SKILL_TAG_A",
            name: "普通攻击",
            rawDescription: "造成$[D__KEY__DAMAGE]点$[K__KEY__ELEMENT]。",
            playCost: [
              { type: "GCG_COST_DICE_ANEMO", count: 1 },
              { type: "GCG_COST_DICE_VOID", count: 2 },
            ],
          },
        ],
      },
    ]);
    setSelectedCharIdx(props.newItems.characters.length);
  };

  const addEntity = () => {
    const id =
      Math.max(339000, ...props.newItems.entities.map((e) => e.id)) + 1;
    updateEnts((list) => [
      ...list,
      {
        id,
        type: "GCG_CARD_EVENT",
        name: `自定义卡牌 ${id}`,
        tags: [],
        playCost: [{ type: "GCG_COST_DICE_SAME", count: 1 }],
        relatedCharacterId: null,
        rawDescription: "抽2张牌。",
        skills: [],
      },
    ]);
    setSelectedEntIdx(props.newItems.entities.length);
  };

  const addKeyword = () => {
    const id =
      Math.max(9000, ...props.newItems.keywords.map((k) => Math.abs(k.id))) + 1;
    updateKws((list) => [
      ...list,
      {
        id,
        name: `自定义关键词 ${id}`,
        rawDescription: "关键词解释内容...",
      },
    ]);
    setSelectedKwIdx(props.newItems.keywords.length);
  };

  const curChar = () => props.newItems.characters[selectedCharIdx()];
  const curEnt = () => props.newItems.entities[selectedEntIdx()];
  const curKw = () => props.newItems.keywords[selectedKwIdx()];

  return (
    <div class="space-y-4">
      {/* Sub-category switcher */}
      <div class="flex items-center gap-1 p-1 rounded-xl bg-stage/80 border border-border">
        {(
          [
            ["character", `角色 (${props.newItems.characters.length})`],
            ["entity", `行动牌/实体 (${props.newItems.entities.length})`],
            ["keyword", `关键词 (${props.newItems.keywords.length})`],
          ] as const
        ).map(([key, label]) => (
          <button
            type="button"
            onClick={() => setCategory(key)}
            class={`flex-1 py-1.5 px-2 rounded-lg text-xs font-medium transition ${
              category() === key
                ? "bg-panel text-ink shadow-2xs"
                : "text-ink-muted hover:text-ink"
            }`}
          >
            {label}
          </button>
        ))}
      </div>

      {/* CHARACTERS */}
      <Show when={category() === "character"}>
        <div class="space-y-3">
          <div class="flex items-center justify-between gap-2">
            <div class="flex flex-wrap gap-1.5">
              <For each={props.newItems.characters}>
                {(ch, idx) => (
                  <button
                    type="button"
                    onClick={() => setSelectedCharIdx(idx())}
                    class={`px-2.5 py-1 rounded-lg border text-xs font-medium ${
                      selectedCharIdx() === idx()
                        ? "border-accent bg-accent-soft text-ink"
                        : "border-border bg-panel text-ink-muted"
                    }`}
                  >
                    {ch.name || `#${ch.id}`}
                  </button>
                )}
              </For>
            </div>
            <button
              type="button"
              onClick={addCharacter}
              class="inline-flex items-center gap-1 px-2.5 py-1 rounded-lg bg-accent text-white text-xs font-medium hover:bg-accent-hover shrink-0"
            >
              <PlusIcon class="w-3.5 h-3.5" />
              <span>新建角色</span>
            </button>
          </div>

          <Show
            when={curChar()}
            fallback={
              <div class="rounded-xl border border-dashed border-border p-8 text-center text-xs text-ink-faint">
                暂无 DIY 角色，点击上方「新建角色」创建自定义角色卡
              </div>
            }
          >
            {(ch) => {
              const cIdx = () => selectedCharIdx();
              const updateThisChar = (patch: Partial<NewCharacterData>) => {
                updateChars((list) => {
                  list[cIdx()] = { ...list[cIdx()], ...patch };
                  return list;
                });
              };
              const updateSkill = (
                sIdx: number,
                patch: Partial<NewSkillData>,
              ) => {
                updateChars((list) => {
                  list[cIdx()].skills[sIdx] = {
                    ...list[cIdx()].skills[sIdx],
                    ...patch,
                  };
                  return list;
                });
              };

              return (
                <div class="rounded-xl border border-border bg-panel p-4 shadow-2xs space-y-3">
                  <div class="flex items-center justify-between border-b border-border/70 pb-2">
                    <span class="text-sm font-semibold text-ink">
                      {ch().name} (#{ch().id})
                    </span>
                    <div class="flex items-center gap-1.5">
                      <button
                        type="button"
                        onClick={() => props.onPreviewCharacter(ch().id)}
                        class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md bg-accent-soft text-accent text-xs font-medium hover:bg-amber-100"
                      >
                        <SparklesIcon class="w-3 h-3" />
                        <span>立即预览</span>
                      </button>
                      <button
                        type="button"
                        onClick={() => {
                          updateChars((list) =>
                            list.filter((_, i) => i !== cIdx()),
                          );
                          setSelectedCharIdx(0);
                        }}
                        class="p-1 rounded text-red-600 hover:bg-red-50"
                      >
                        <TrashIcon class="w-3.5 h-3.5" />
                      </button>
                    </div>
                  </div>

                  <div class="grid grid-cols-2 gap-2.5">
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">ID</label>
                      <input
                        type="number"
                        value={ch().id}
                        onInput={(e) =>
                          updateThisChar({
                            id: Number(e.currentTarget.value) || 0,
                          })
                        }
                        class="w-full px-2.5 py-1.5 text-sm rounded-lg border border-border bg-panel-subtle/50"
                      />
                    </div>
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">
                        角色名称
                      </label>
                      <input
                        type="text"
                        value={ch().name}
                        onInput={(e) =>
                          updateThisChar({ name: e.currentTarget.value })
                        }
                        class="w-full px-2.5 py-1.5 text-sm rounded-lg border border-border bg-panel-subtle/50"
                      />
                    </div>
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">
                        生命值 (HP)
                      </label>
                      <input
                        type="number"
                        value={ch().hp}
                        onInput={(e) =>
                          updateThisChar({
                            hp: Number(e.currentTarget.value) || 0,
                          })
                        }
                        class="w-full px-2.5 py-1.5 text-sm rounded-lg border border-border bg-panel-subtle/50"
                      />
                    </div>
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">
                        充能上限
                      </label>
                      <input
                        type="number"
                        value={ch().maxEnergy}
                        onInput={(e) =>
                          updateThisChar({
                            maxEnergy: Number(e.currentTarget.value) || 0,
                          })
                        }
                        class="w-full px-2.5 py-1.5 text-sm rounded-lg border border-border bg-panel-subtle/50"
                      />
                    </div>
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">
                        元素
                      </label>
                      <select
                        value={ch().elementTag}
                        onChange={(e) =>
                          updateThisChar({
                            elementTag: e.currentTarget.value,
                          })
                        }
                        class="w-full px-2 py-1.5 text-xs rounded-lg border border-border bg-panel"
                      >
                        <For each={ELEMENT_TAG_KEYS}>
                          {(t) => <option value={t}>{tagText()[t] || t}</option>}
                        </For>
                      </select>
                    </div>
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">
                        武器类型
                      </label>
                      <select
                        value={ch().weaponTag}
                        onChange={(e) =>
                          updateThisChar({ weaponTag: e.currentTarget.value })
                        }
                        class="w-full px-2 py-1.5 text-xs rounded-lg border border-border bg-panel"
                      >
                        <For each={WEAPON_TAG_KEYS}>
                          {(t) => <option value={t}>{tagText()[t] || t}</option>}
                        </For>
                      </select>
                    </div>
                  </div>

                  <div>
                    <label class="text-xs text-ink-muted block mb-1">
                      阵营 / 额外标签
                    </label>
                    <div class="flex flex-wrap gap-1.5">
                      <For each={FACTION_AND_OTHER_TAG_KEYS}>
                        {(tag) => {
                          const active = () => ch().tags.includes(tag);
                          return (
                            <button
                              type="button"
                              onClick={() => {
                                const next = active()
                                  ? ch().tags.filter((t) => t !== tag)
                                  : [...ch().tags, tag];
                                updateThisChar({ tags: next });
                              }}
                              class={`px-2 py-0.5 rounded text-[11px] border transition ${
                                active()
                                  ? "border-accent bg-accent-soft text-ink font-medium"
                                  : "border-border text-ink-muted hover:text-ink"
                              }`}
                            >
                              {tagText()[tag] || tag}
                            </button>
                          );
                        }}
                      </For>
                    </div>
                  </div>

                  <div>
                    <label class="text-xs text-ink-muted block mb-1">
                      卡面图片 URL 或本地上传
                    </label>
                    <div class="flex items-center gap-2">
                      <input
                        type="text"
                        value={ch().cardFaceUrl}
                        onInput={(e) =>
                          updateThisChar({ cardFaceUrl: e.currentTarget.value })
                        }
                        placeholder="https://... 或 data:image/png;base64,..."
                        class="flex-1 px-2.5 py-1.5 text-xs font-mono rounded-lg border border-border bg-panel-subtle/50"
                      />
                      <FileImageUploadBtn
                        onLoaded={(url) => updateThisChar({ cardFaceUrl: url })}
                      />
                    </div>
                  </div>

                  <div>
                    <label class="text-xs text-ink-muted block mb-1">
                      角色故事
                    </label>
                    <textarea
                      rows={2}
                      value={ch().storyText ?? ""}
                      onInput={(e) =>
                        updateThisChar({ storyText: e.currentTarget.value })
                      }
                      class="w-full px-2.5 py-1.5 text-xs rounded-lg border border-border bg-panel-subtle/50"
                    />
                  </div>

                  {/* Skills */}
                  <div class="pt-2 border-t border-border/70 space-y-2.5">
                    <div class="flex items-center justify-between">
                      <span class="text-xs font-semibold text-ink-muted">
                        技能列表 ({ch().skills.length})
                      </span>
                      <button
                        type="button"
                        onClick={() =>
                          updateThisChar({
                            skills: [
                              ...ch().skills,
                              {
                                id: ch().id * 10 + ch().skills.length + 1,
                                type: "GCG_SKILL_TAG_E",
                                name: "新技能",
                                rawDescription: "",
                                playCost: [],
                              },
                            ],
                          })
                        }
                        class="text-xs text-accent hover:underline"
                      >
                        + 添加技能
                      </button>
                    </div>

                    <For each={ch().skills}>
                      {(sk, sIdx) => (
                        <div class="rounded-lg border border-border bg-panel-subtle/60 p-3 space-y-2">
                          <div class="flex items-center justify-between gap-2">
                            <span class="text-xs font-medium text-ink">
                              技能 #{sIdx() + 1} · {sk.name}
                            </span>
                            <button
                              type="button"
                              onClick={() =>
                                updateThisChar({
                                  skills: ch().skills.filter(
                                    (_, i) => i !== sIdx(),
                                  ),
                                })
                              }
                              class="text-ink-muted hover:text-red-600"
                            >
                              <TrashIcon class="w-3.5 h-3.5" />
                            </button>
                          </div>
                          <div class="grid grid-cols-3 gap-2">
                            <input
                              type="number"
                              value={sk.id}
                              onInput={(e) =>
                                updateSkill(sIdx(), {
                                  id: Number(e.currentTarget.value) || 0,
                                })
                              }
                              placeholder="ID"
                              class="px-2 py-1 text-xs rounded border border-border bg-panel"
                            />
                            <input
                              type="text"
                              value={sk.name}
                              onInput={(e) =>
                                updateSkill(sIdx(), {
                                  name: e.currentTarget.value,
                                })
                              }
                              placeholder="技能名"
                              class="px-2 py-1 text-xs rounded border border-border bg-panel"
                            />
                            <select
                              value={sk.type}
                              onChange={(e) =>
                                updateSkill(sIdx(), {
                                  type: e.currentTarget.value,
                                })
                              }
                              class="px-2 py-1 text-xs rounded border border-border bg-panel"
                            >
                              <For each={SKILL_TYPE_KEYS}>
                                {(t) => (
                                  <option value={t}>{tagText()[t] || t}</option>
                                )}
                              </For>
                            </select>
                          </div>
                          <div class="flex items-center gap-1.5">
                            <input
                              type="text"
                              value={sk.iconUrl ?? ""}
                              onInput={(e) =>
                                updateSkill(sIdx(), {
                                  iconUrl: e.currentTarget.value,
                                })
                              }
                              placeholder="技能图标 URL 或上传（可选）"
                              class="flex-1 px-2 py-1 text-xs font-mono rounded border border-border bg-panel"
                            />
                            <FileImageUploadBtn
                              onLoaded={(url) =>
                                updateSkill(sIdx(), { iconUrl: url })
                              }
                            />
                          </div>
                          <CostListEditor
                            costs={sk.playCost}
                            onChange={(playCost) =>
                              updateSkill(sIdx(), { playCost })
                            }
                          />
                          <textarea
                            rows={3}
                            value={sk.rawDescription}
                            onInput={(e) =>
                              updateSkill(sIdx(), {
                                rawDescription: e.currentTarget.value,
                              })
                            }
                            placeholder="技能描述（支持 $[K101]、{SPRITE_PRESET#1108}、<b> 等标记）"
                            class="w-full px-2 py-1.5 text-xs font-mono rounded border border-border bg-panel"
                          />
                        </div>
                      )}
                    </For>
                  </div>
                </div>
              );
            }}
          </Show>
        </div>
      </Show>

      {/* ENTITIES / ACTION CARDS */}
      <Show when={category() === "entity"}>
        <div class="space-y-3">
          <div class="flex items-center justify-between gap-2">
            <div class="flex flex-wrap gap-1.5">
              <For each={props.newItems.entities}>
                {(ent, idx) => (
                  <button
                    type="button"
                    onClick={() => setSelectedEntIdx(idx())}
                    class={`px-2.5 py-1 rounded-lg border text-xs font-medium ${
                      selectedEntIdx() === idx()
                        ? "border-accent bg-accent-soft text-ink"
                        : "border-border bg-panel text-ink-muted"
                    }`}
                  >
                    {ent.name || `#${ent.id}`}
                  </button>
                )}
              </For>
            </div>
            <button
              type="button"
              onClick={addEntity}
              class="inline-flex items-center gap-1 px-2.5 py-1 rounded-lg bg-accent text-white text-xs font-medium hover:bg-accent-hover shrink-0"
            >
              <PlusIcon class="w-3.5 h-3.5" />
              <span>新建行动牌 / 实体</span>
            </button>
          </div>

          <Show
            when={curEnt()}
            fallback={
              <div class="rounded-xl border border-dashed border-border p-8 text-center text-xs text-ink-faint">
                暂无 DIY 行动牌 / 衍生物，点击上方按钮新建
              </div>
            }
          >
            {(ent) => {
              const eIdx = () => selectedEntIdx();
              const updateThisEnt = (patch: Partial<NewEntityData>) => {
                updateEnts((list) => {
                  list[eIdx()] = { ...list[eIdx()], ...patch };
                  return list;
                });
              };

              return (
                <div class="rounded-xl border border-border bg-panel p-4 shadow-2xs space-y-3">
                  <div class="flex items-center justify-between border-b border-border/70 pb-2">
                    <span class="text-sm font-semibold text-ink">
                      {ent().name} (#{ent().id})
                    </span>
                    <div class="flex items-center gap-1.5">
                      <button
                        type="button"
                        onClick={() => props.onPreviewActionCard(ent().id)}
                        class="inline-flex items-center gap-1 px-2.5 py-1 rounded-md bg-accent-soft text-accent text-xs font-medium hover:bg-amber-100"
                      >
                        <SparklesIcon class="w-3 h-3" />
                        <span>立即预览</span>
                      </button>
                      <button
                        type="button"
                        onClick={() => {
                          updateEnts((list) =>
                            list.filter((_, i) => i !== eIdx()),
                          );
                          setSelectedEntIdx(0);
                        }}
                        class="p-1 rounded text-red-600 hover:bg-red-50"
                      >
                        <TrashIcon class="w-3.5 h-3.5" />
                      </button>
                    </div>
                  </div>

                  <div class="grid grid-cols-2 gap-2.5">
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">ID</label>
                      <input
                        type="number"
                        value={ent().id}
                        onInput={(e) =>
                          updateThisEnt({
                            id: Number(e.currentTarget.value) || 0,
                          })
                        }
                        class="w-full px-2.5 py-1.5 text-sm rounded-lg border border-border bg-panel-subtle/50"
                      />
                    </div>
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">
                        名称
                      </label>
                      <input
                        type="text"
                        value={ent().name}
                        onInput={(e) =>
                          updateThisEnt({ name: e.currentTarget.value })
                        }
                        class="w-full px-2.5 py-1.5 text-sm rounded-lg border border-border bg-panel-subtle/50"
                      />
                    </div>
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">
                        类型
                      </label>
                      <select
                        value={ent().type}
                        onChange={(e) =>
                          updateThisEnt({ type: e.currentTarget.value })
                        }
                        class="w-full px-2 py-1.5 text-xs rounded-lg border border-border bg-panel"
                      >
                        <For each={ENTITY_TYPE_KEYS}>
                          {(t) => <option value={t}>{tagText()[t] || t}</option>}
                        </For>
                      </select>
                    </div>
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">
                        关联角色 ID（可选）
                      </label>
                      <input
                        type="number"
                        value={ent().relatedCharacterId ?? ""}
                        onInput={(e) =>
                          updateThisEnt({
                            relatedCharacterId: e.currentTarget.value
                              ? Number(e.currentTarget.value)
                              : null,
                          })
                        }
                        placeholder="留空则不关联"
                        class="w-full px-2.5 py-1.5 text-sm rounded-lg border border-border bg-panel-subtle/50"
                      />
                    </div>
                  </div>

                  <div>
                    <label class="text-xs text-ink-muted block mb-1">
                      卡面图片 URL（行动牌）或上传
                    </label>
                    <div class="flex items-center gap-2">
                      <input
                        type="text"
                        value={ent().cardFaceUrl ?? ""}
                        onInput={(e) =>
                          updateThisEnt({ cardFaceUrl: e.currentTarget.value })
                        }
                        class="flex-1 px-2.5 py-1.5 text-xs font-mono rounded-lg border border-border bg-panel-subtle/50"
                      />
                      <FileImageUploadBtn
                        onLoaded={(url) => updateThisEnt({ cardFaceUrl: url })}
                      />
                    </div>
                  </div>

                  <div>
                    <label class="text-xs text-ink-muted block mb-1">
                      图标 URL（衍生物）或上传
                    </label>
                    <div class="flex items-center gap-2">
                      <input
                        type="text"
                        value={ent().buffIconUrl ?? ""}
                        onInput={(e) =>
                          updateThisEnt({ buffIconUrl: e.currentTarget.value })
                        }
                        class="flex-1 px-2.5 py-1.5 text-xs font-mono rounded-lg border border-border bg-panel-subtle/50"
                      />
                      <FileImageUploadBtn
                        onLoaded={(url) => updateThisEnt({ buffIconUrl: url })}
                      />
                    </div>
                  </div>

                  <div>
                    <label class="text-xs text-ink-muted block mb-1">标签</label>
                    <div class="flex flex-wrap gap-1.5">
                      <For each={ACTION_CARD_TAG_KEYS}>
                        {(tag) => {
                          const active = () => ent().tags.includes(tag);
                          return (
                            <button
                              type="button"
                              onClick={() => {
                                const next = active()
                                  ? ent().tags.filter((t) => t !== tag)
                                  : [...ent().tags, tag];
                                updateThisEnt({ tags: next });
                              }}
                              class={`px-2 py-0.5 rounded text-[11px] border ${
                                active()
                                  ? "border-accent bg-accent-soft text-ink font-medium"
                                  : "border-border text-ink-muted"
                              }`}
                            >
                              {tagText()[tag] || tag}
                            </button>
                          );
                        }}
                      </For>
                    </div>
                  </div>

                  <CostListEditor
                    costs={ent().playCost}
                    onChange={(playCost) => updateThisEnt({ playCost })}
                  />

                  <div>
                    <label class="text-xs text-ink-muted block mb-1">描述</label>
                    <textarea
                      rows={3}
                      value={ent().rawDescription}
                      onInput={(e) =>
                        updateThisEnt({ rawDescription: e.currentTarget.value })
                      }
                      class="w-full px-2.5 py-1.5 text-xs font-mono rounded-lg border border-border bg-panel-subtle/50"
                    />
                  </div>
                </div>
              );
            }}
          </Show>
        </div>
      </Show>

      {/* KEYWORDS */}
      <Show when={category() === "keyword"}>
        <div class="space-y-3">
          <div class="flex items-center justify-between gap-2">
            <div class="flex flex-wrap gap-1.5">
              <For each={props.newItems.keywords}>
                {(kw, idx) => (
                  <button
                    type="button"
                    onClick={() => setSelectedKwIdx(idx())}
                    class={`px-2.5 py-1 rounded-lg border text-xs font-medium ${
                      selectedKwIdx() === idx()
                        ? "border-accent bg-accent-soft text-ink"
                        : "border-border bg-panel text-ink-muted"
                    }`}
                  >
                    {kw.name || `#${kw.id}`}
                  </button>
                )}
              </For>
            </div>
            <button
              type="button"
              onClick={addKeyword}
              class="inline-flex items-center gap-1 px-2.5 py-1 rounded-lg bg-accent text-white text-xs font-medium hover:bg-accent-hover shrink-0"
            >
              <PlusIcon class="w-3.5 h-3.5" />
              <span>新建关键词</span>
            </button>
          </div>

          <Show
            when={curKw()}
            fallback={
              <div class="rounded-xl border border-dashed border-border p-8 text-center text-xs text-ink-faint">
                暂无自定义关键词（可在技能描述中以 $[K9001] 引用）
              </div>
            }
          >
            {(kw) => {
              const kIdx = () => selectedKwIdx();
              const updateThisKw = (patch: Partial<NewKeywordData>) => {
                updateKws((list) => {
                  list[kIdx()] = { ...list[kIdx()], ...patch };
                  return list;
                });
              };
              return (
                <div class="rounded-xl border border-border bg-panel p-4 shadow-2xs space-y-3">
                  <div class="flex items-center justify-between">
                    <span class="text-sm font-semibold text-ink">
                      {kw().name} ($[K{Math.abs(kw().id)}])
                    </span>
                    <button
                      type="button"
                      onClick={() => {
                        updateKws((list) =>
                          list.filter((_, i) => i !== kIdx()),
                        );
                        setSelectedKwIdx(0);
                      }}
                      class="p-1 text-red-600 hover:bg-red-50 rounded"
                    >
                      <TrashIcon class="w-3.5 h-3.5" />
                    </button>
                  </div>
                  <div class="grid grid-cols-2 gap-2.5">
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">ID</label>
                      <input
                        type="number"
                        value={kw().id}
                        onInput={(e) =>
                          updateThisKw({
                            id: Number(e.currentTarget.value) || 0,
                          })
                        }
                        class="w-full px-2.5 py-1.5 text-sm rounded-lg border border-border bg-panel-subtle/50"
                      />
                    </div>
                    <div>
                      <label class="text-xs text-ink-muted block mb-1">
                        关键词名称
                      </label>
                      <input
                        type="text"
                        value={kw().name}
                        onInput={(e) =>
                          updateThisKw({ name: e.currentTarget.value })
                        }
                        class="w-full px-2.5 py-1.5 text-sm rounded-lg border border-border bg-panel-subtle/50"
                      />
                    </div>
                  </div>
                  <div>
                    <label class="text-xs text-ink-muted block mb-1">
                      关键词解释描述
                    </label>
                    <textarea
                      rows={3}
                      value={kw().rawDescription}
                      onInput={(e) =>
                        updateThisKw({ rawDescription: e.currentTarget.value })
                      }
                      class="w-full px-2.5 py-1.5 text-xs font-mono rounded-lg border border-border bg-panel-subtle/50"
                    />
                  </div>
                </div>
              );
            }}
          </Show>
        </div>
      </Show>
    </div>
  );
};
