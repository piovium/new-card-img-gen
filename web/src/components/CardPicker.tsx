import { createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { CheckIcon, ChevronDownIcon, SearchIcon } from "./Icons";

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
        class="w-full min-h-[52px] flex items-center justify-between gap-3 px-3.5 py-2.5 text-left hover:bg-black/[0.025] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-apple-blue/35 transition rounded-[12px] cursor-pointer"
      >
        <div class="flex items-center gap-3 min-w-0">
          <Show
            when={selectedItem()?.thumbUrl}
            fallback={
              <div class="w-8 h-10 rounded-[6px] bg-stage border border-black/[0.06] flex items-center justify-center text-[10px] font-mono text-label-tertiary shrink-0">
                ID
              </div>
            }
          >
            {(src) => (
              <img
                src={src()}
                alt=""
                class="w-8 h-10 rounded-[6px] object-cover border border-black/[0.08] bg-stage shrink-0"
                loading="lazy"
              />
            )}
          </Show>
          <div class="min-w-0 flex-1">
            <div class="flex items-center gap-1.5">
              <span class="font-medium text-[14px] text-label truncate">
                {selectedItem()?.name || props.placeholder || "未命名卡牌"}
              </span>
              <Show when={selectedItem()?.isDiy}>
                <span class="px-1.5 py-0.5 text-[10px] font-semibold rounded-[5px] bg-apple-blue/10 text-apple-blue shrink-0">
                  DIY
                </span>
              </Show>
            </div>
            <div class="text-[12px] text-label-secondary truncate mt-0.5">
              <span class="font-mono">#{props.value}</span>
              <Show when={selectedItem()?.subtitle}>
                {(sub) => <span class="ml-1.5">· {sub()}</span>}
              </Show>
            </div>
          </div>
        </div>
        <ChevronDownIcon
          class={`w-4 h-4 text-label-tertiary shrink-0 transition-transform duration-150 ${
            open() ? "rotate-180 text-apple-blue" : ""
          }`}
        />
      </button>

      <Show when={open()}>
        <div class="absolute left-0 right-0 top-full mt-1.5 z-50 rounded-[14px] border border-black/[0.08] bg-white/95 backdrop-blur-xl shadow-[0_18px_48px_rgba(0,0,0,0.14),0_2px_8px_rgba(0,0,0,0.06)] overflow-hidden">
          <div class="p-2 border-b border-black/[0.06]">
            <div class="flex items-center gap-2 px-2.5 py-1.5 rounded-[8px] bg-black/[0.05]">
              <SearchIcon class="w-3.5 h-3.5 text-label-tertiary shrink-0" />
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
                class="w-full text-[13px] bg-transparent text-label placeholder:text-label-tertiary focus:outline-none"
              />
            </div>
          </div>

          <div class="max-h-72 overflow-y-auto thin-scroll p-1.5 space-y-0.5">
            <Show
              when={
                numericQuery() !== null &&
                !filtered().some((i) => i.id === numericQuery())
              }
            >
              <button
                type="button"
                onClick={() => selectId(numericQuery()!)}
                class="w-full flex items-center justify-between px-2.5 py-2 rounded-[8px] text-[13px] text-apple-blue hover:bg-apple-blue/10 transition cursor-pointer"
              >
                <span>直接使用 ID #{numericQuery()}</span>
                <span class="text-[11px] opacity-80">回车确认</span>
              </button>
            </Show>

            <For
              each={filtered()}
              fallback={
                <div class="py-8 text-center text-[12px] text-label-tertiary">
                  无匹配卡牌
                </div>
              }
            >
              {(item) => {
                const isSelected = () => item.id === props.value;
                return (
                  <button
                    type="button"
                    onClick={() => selectId(item.id)}
                    class={`w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-[8px] text-left transition cursor-pointer ${
                      isSelected()
                        ? "bg-apple-blue/10 text-apple-blue"
                        : "hover:bg-black/[0.04] text-label"
                    }`}
                  >
                    <Show
                      when={item.thumbUrl}
                      fallback={
                        <div class="w-6 h-8 rounded-[5px] bg-stage border border-black/[0.06] flex items-center justify-center text-[9px] font-mono text-label-tertiary shrink-0">
                          ?
                        </div>
                      }
                    >
                      {(src) => (
                        <img
                          src={src()}
                          alt=""
                          class="w-6 h-8 rounded-[5px] object-cover border border-black/[0.06] bg-stage shrink-0"
                          loading="lazy"
                        />
                      )}
                    </Show>
                    <div class="min-w-0 flex-1">
                      <div class="flex items-center gap-1.5">
                        <span class="text-[13px] font-medium truncate">
                          {item.name}
                        </span>
                        <Show when={item.isDiy}>
                          <span class="px-1 py-0.5 text-[10px] rounded bg-apple-blue/10 text-apple-blue shrink-0">
                            DIY
                          </span>
                        </Show>
                      </div>
                      <Show when={item.englishName || item.subtitle}>
                        <div class="text-[11px] text-label-secondary truncate">
                          {item.subtitle || item.englishName}
                        </div>
                      </Show>
                    </div>
                    <span class="text-[11px] font-mono text-label-tertiary shrink-0">
                      #{item.id}
                    </span>
                    <Show when={isSelected()}>
                      <CheckIcon class="w-3.5 h-3.5 text-apple-blue shrink-0" />
                    </Show>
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
