import { createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { ChevronDownIcon, SearchIcon } from "./Icons";

export interface CardPickerItem {
  id: number;
  name: string;
  englishName?: string;
  subtitle?: string;
  thumbUrl?: string;
  isDiy?: boolean;
}

interface CardPickerProps {
  value: number;
  items: CardPickerItem[];
  placeholder?: string;
  onChange: (id: number) => void;
}

export const CardPicker = (props: CardPickerProps) => {
  const [open, setOpen] = createSignal(false);
  const [query, setQuery] = createSignal("");
  let rootEl!: HTMLDivElement;
  let searchEl!: HTMLInputElement;

  const selectedItem = createMemo(() =>
    props.items.find((item) => item.id === props.value),
  );

  const filtered = createMemo(() => {
    const q = query().trim().toLowerCase();
    if (!q) return props.items.slice(0, 60);
    const out: CardPickerItem[] = [];
    for (const item of props.items) {
      if (
        item.name.toLowerCase().includes(q) ||
        (item.englishName && item.englishName.toLowerCase().includes(q)) ||
        String(item.id).includes(q)
      ) {
        out.push(item);
        if (out.length >= 60) break;
      }
    }
    return out;
  });

  const numericQuery = createMemo(() => {
    const q = query().trim();
    if (!/^-?\d+$/.test(q)) return null;
    const n = Number(q);
    return Number.isSafeInteger(n) ? n : null;
  });

  const handleOpen = () => {
    const next = !open();
    setOpen(next);
    if (next) {
      setQuery("");
      queueMicrotask(() => searchEl?.focus());
    }
  };

  const selectId = (id: number) => {
    props.onChange(id);
    setOpen(false);
    setQuery("");
  };

  onMount(() => {
    const onPointerDown = (e: PointerEvent) => {
      if (open() && rootEl && !rootEl.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    document.addEventListener("pointerdown", onPointerDown);
    onCleanup(() => document.removeEventListener("pointerdown", onPointerDown));
  });

  return (
    <div class="relative" ref={rootEl}>
      <button
        type="button"
        onClick={handleOpen}
        class="w-full flex items-center justify-between gap-2.5 px-3 py-2 rounded-lg border border-border bg-panel hover:border-border-strong focus:outline-none focus:ring-2 focus:ring-accent/25 transition text-left"
      >
        <div class="flex items-center gap-2.5 min-w-0">
          <Show
            when={selectedItem()?.thumbUrl}
            fallback={
              <div class="w-7 h-9 rounded bg-stage border border-border flex items-center justify-center text-[10px] font-mono text-ink-faint shrink-0">
                ID
              </div>
            }
          >
            {(src) => (
              <img
                src={src()}
                alt=""
                class="w-7 h-9 rounded object-cover border border-border bg-stage shrink-0"
                loading="lazy"
              />
            )}
          </Show>
          <div class="min-w-0 flex-1">
            <div class="flex items-center gap-1.5">
              <span class="font-medium text-sm text-ink truncate">
                {selectedItem()?.name || props.placeholder || "未命名卡牌"}
              </span>
              <Show when={selectedItem()?.isDiy}>
                <span class="px-1.5 py-0.5 text-[10px] font-medium rounded bg-accent-soft text-accent shrink-0">
                  DIY
                </span>
              </Show>
            </div>
            <div class="text-xs text-ink-muted font-mono truncate">
              #{props.value}
              <Show when={selectedItem()?.subtitle}>
                {(sub) => <span class="font-sans ml-1.5">· {sub()}</span>}
              </Show>
            </div>
          </div>
        </div>
        <ChevronDownIcon
          class={`w-4 h-4 text-ink-muted shrink-0 transition-transform ${
            open() ? "rotate-180" : ""
          }`}
        />
      </button>

      <Show when={open()}>
        <div class="absolute left-0 right-0 top-full mt-1.5 z-40 rounded-xl border border-border-strong bg-panel shadow-xl overflow-hidden">
          <div class="p-2 border-b border-border bg-panel-subtle flex items-center gap-2">
            <SearchIcon class="w-4 h-4 text-ink-faint shrink-0" />
            <input
              ref={searchEl}
              type="text"
              value={query()}
              onInput={(e) => setQuery(e.currentTarget.value)}
              onKeyDown={(e) => {
                if (e.key === "Enter") {
                  e.preventDefault();
                  const first = filtered()[0];
                  if (first) {
                    selectId(first.id);
                  } else if (numericQuery() !== null) {
                    selectId(numericQuery()!);
                  }
                } else if (e.key === "Escape") {
                  setOpen(false);
                }
              }}
              placeholder="搜索中文 / 英文名 / 卡牌 ID..."
              class="w-full text-sm bg-transparent text-ink placeholder:text-ink-faint focus:outline-none"
            />
          </div>

          <div class="max-h-72 overflow-y-auto thin-scroll p-1">
            <Show
              when={
                numericQuery() !== null &&
                !filtered().some((i) => i.id === numericQuery())
              }
            >
              <button
                type="button"
                onClick={() => selectId(numericQuery()!)}
                class="w-full flex items-center justify-between px-2.5 py-2 rounded-lg text-sm text-accent hover:bg-accent-soft/60 transition"
              >
                <span>直接使用 ID #{numericQuery()}</span>
                <span class="text-xs">回车确认</span>
              </button>
            </Show>

            <For
              each={filtered()}
              fallback={
                <div class="py-6 text-center text-xs text-ink-faint">
                  未找到匹配卡牌
                </div>
              }
            >
              {(item) => {
                const isSelected = () => item.id === props.value;
                return (
                  <button
                    type="button"
                    onClick={() => selectId(item.id)}
                    class={`w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg text-left transition ${
                      isSelected()
                        ? "bg-accent-soft text-ink"
                        : "hover:bg-panel-subtle text-ink"
                    }`}
                  >
                    <Show
                      when={item.thumbUrl}
                      fallback={
                        <div class="w-6 h-8 rounded bg-stage border border-border flex items-center justify-center text-[9px] font-mono text-ink-faint shrink-0">
                          ?
                        </div>
                      }
                    >
                      {(src) => (
                        <img
                          src={src()}
                          alt=""
                          class="w-6 h-8 rounded object-cover border border-border bg-stage shrink-0"
                          loading="lazy"
                        />
                      )}
                    </Show>
                    <div class="min-w-0 flex-1">
                      <div class="flex items-center gap-1.5">
                        <span class="text-sm font-medium truncate">
                          {item.name}
                        </span>
                        <Show when={item.isDiy}>
                          <span class="px-1 py-0.5 text-[10px] rounded bg-accent-soft text-accent shrink-0">
                            DIY
                          </span>
                        </Show>
                      </div>
                      <Show when={item.englishName || item.subtitle}>
                        <div class="text-[11px] text-ink-muted truncate">
                          {item.subtitle || item.englishName}
                        </div>
                      </Show>
                    </div>
                    <span class="text-xs font-mono text-ink-faint shrink-0">
                      #{item.id}
                    </span>
                  </button>
                );
              }}
            </For>
          </div>
        </div>
      </Show>
    </div>
  );
};
