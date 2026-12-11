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
        class="w-full min-h-[52px] flex items-center justify-between gap-3 px-3.5 py-2 text-left hover:bg-black/[0.025] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-apple-blue/35 transition cursor-pointer"
      >
        <div class="flex items-center gap-3 min-w-0">
          <img
            src={cardbackImageUrl(props.value)}
            alt={props.value}
            class="w-7 h-10 rounded-[5px] object-cover border border-black/[0.08] bg-stage shrink-0"
          />
          <div class="min-w-0">
            <div class="text-[14px] font-medium text-label truncate">
              {selectedLabel()}
            </div>
            <div class="text-[11px] text-label-tertiary font-mono truncate">
              {props.value}
            </div>
          </div>
        </div>
        <div class="flex items-center gap-1.5 text-[12px] text-label-secondary shrink-0">
          <span>卡背</span>
          <ChevronDownIcon
            class={`w-4 h-4 text-label-tertiary transition-transform duration-150 ${
              open() ? "rotate-180 text-apple-blue" : ""
            }`}
          />
        </div>
      </button>

      <Show when={open()}>
        <div class="absolute left-0 right-0 top-full mt-1.5 z-50 rounded-[14px] border border-black/[0.08] bg-white/95 backdrop-blur-xl shadow-[0_18px_48px_rgba(0,0,0,0.14),0_2px_8px_rgba(0,0,0,0.06)] overflow-hidden">
          <div class="p-2.5 border-b border-black/[0.06] space-y-2">
            <div class="flex items-center gap-2 px-2.5 py-1.5 rounded-[8px] bg-black/[0.05]">
              <SearchIcon class="w-3.5 h-3.5 text-label-tertiary shrink-0" />
              <input
                type="text"
                value={query()}
                onInput={(e) => setQuery(e.currentTarget.value)}
                placeholder="搜索卡背名称..."
                class="w-full text-[12px] bg-transparent text-label placeholder:text-label-tertiary focus:outline-none"
              />
            </div>
            <input
              type="text"
              value={props.value}
              onInput={(e) => props.onChange(e.currentTarget.value)}
              placeholder="或输入自定义卡背资源名"
              class="w-full text-[11px] font-mono px-2.5 py-1.5 apple-input"
            />
          </div>

          <div class="max-h-72 overflow-y-auto thin-scroll p-2.5 grid grid-cols-4 gap-2">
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
                    class={`flex flex-col items-center p-1.5 rounded-[10px] border transition cursor-pointer ${
                      active()
                        ? "border-apple-blue bg-apple-blue/8 ring-1 ring-apple-blue"
                        : "border-transparent hover:bg-black/[0.04]"
                    }`}
                  >
                    <img
                      src={cardbackImageUrl(item.id)}
                      alt={item.label}
                      loading="lazy"
                      class="w-12 h-[74px] rounded-[5px] object-cover shadow-xs"
                    />
                    <span
                      class={`mt-1 text-[11px] leading-tight truncate w-full text-center ${
                        active() ? "text-apple-blue font-medium" : "text-label"
                      }`}
                    >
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
