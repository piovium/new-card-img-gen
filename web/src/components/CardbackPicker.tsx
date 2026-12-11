import { createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { cardbackImageUrl } from "../lib/cardHelpers";
import { CARDBACK_LIST } from "../lib/constants";
import { ChevronDownIcon, SearchIcon } from "./Icons";

interface CardbackPickerProps {
  value: string;
  onChange: (id: string) => void;
}

export const CardbackPicker = (props: CardbackPickerProps) => {
  const [open, setOpen] = createSignal(false);
  const [query, setQuery] = createSignal("");
  let rootEl!: HTMLDivElement;

  const selectedLabel = createMemo(() => {
    return (
      CARDBACK_LIST.find((c) => c.id === props.value)?.label || props.value
    );
  });

  const filtered = createMemo(() => {
    const q = query().trim().toLowerCase();
    if (!q) return CARDBACK_LIST;
    return CARDBACK_LIST.filter(
      (c) =>
        c.label.toLowerCase().includes(q) || c.id.toLowerCase().includes(q),
    );
  });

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
        onClick={() => setOpen((v) => !v)}
        class="w-full flex items-center justify-between gap-2.5 px-3 py-2 rounded-lg border border-border bg-panel hover:border-border-strong focus:outline-none focus:ring-2 focus:ring-accent/25 transition text-left"
      >
        <div class="flex items-center gap-2.5 min-w-0">
          <img
            src={cardbackImageUrl(props.value)}
            alt={props.value}
            class="w-7 h-10 rounded object-cover border border-border bg-stage shrink-0"
          />
          <div class="min-w-0">
            <div class="text-sm font-medium text-ink truncate">
              {selectedLabel()}
            </div>
            <div class="text-xs text-ink-muted font-mono truncate">
              {props.value}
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
          <div class="p-2 border-b border-border bg-panel-subtle space-y-2">
            <div class="flex items-center gap-2 px-2 py-1 rounded-md border border-border bg-panel">
              <SearchIcon class="w-3.5 h-3.5 text-ink-faint shrink-0" />
              <input
                type="text"
                value={query()}
                onInput={(e) => setQuery(e.currentTarget.value)}
                placeholder="筛选牌背名称或文件名..."
                class="w-full text-xs bg-transparent text-ink placeholder:text-ink-faint focus:outline-none"
              />
            </div>
            <div class="flex items-center gap-1.5">
              <input
                type="text"
                value={props.value}
                onInput={(e) => props.onChange(e.currentTarget.value)}
                placeholder="自定义牌背名 (如 UI_Gcg_CardBack_NodKrai)"
                class="w-full text-xs font-mono px-2 py-1 rounded-md border border-border bg-panel text-ink focus:outline-none focus:border-accent"
              />
            </div>
          </div>

          <div class="max-h-72 overflow-y-auto thin-scroll p-2 grid grid-cols-4 gap-2">
            <For each={filtered()}>
              {(item) => {
                const active = () => item.id === props.value;
                return (
                  <button
                    type="button"
                    onClick={() => {
                      props.onChange(item.id);
                      setOpen(false);
                    }}
                    title={`${item.label} (${item.id})`}
                    class={`group flex flex-col items-center p-1.5 rounded-lg border transition ${
                      active()
                        ? "border-accent bg-accent-soft/70 ring-1 ring-accent"
                        : "border-border/70 hover:border-border-strong hover:bg-panel-subtle"
                    }`}
                  >
                    <img
                      src={cardbackImageUrl(item.id)}
                      alt={item.label}
                      loading="lazy"
                      class="w-12 h-[74px] rounded object-cover shadow-xs"
                    />
                    <span class="mt-1 text-[11px] text-ink leading-tight truncate w-full text-center">
                      {item.label}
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
