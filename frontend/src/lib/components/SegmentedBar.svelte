<script lang="ts" generics="T extends { key: string | number; value: number; color: string }">
  import { TOOLTIP_CLOSE_DELAY, tooltipOwner } from "$lib/tooltips.svelte";
  import { Tooltip } from "bits-ui";
  import type { Snippet } from "svelte";

  const id = $props.id();

  const { segments, tooltip }: { segments: T[]; tooltip: Snippet<[T]> } = $props();

  // bits-ui has no option to delay closing the tooltip, so its open state is controlled here.
  let shown = $state<T["key"]>();
  let timer: ReturnType<typeof setTimeout>;
  const active = $derived(tooltipOwner.id === id ? shown : undefined);

  function show(key: T["key"]) {
    clearTimeout(timer);
    shown = key;
    tooltipOwner.id = id;
  }

  // On touch, a tap opens the tooltip and a tap outside closes it.
  function enter(event: PointerEvent, key: T["key"]) {
    if (event.pointerType !== "touch") show(key);
  }

  function leave(event: PointerEvent) {
    if (event.pointerType === "touch") return;
    timer = setTimeout(() => (shown = undefined), TOOLTIP_CLOSE_DELAY);
  }

  // A tap on another segment opens its tooltip before this one is told to close.
  function dismiss(key: T["key"]) {
    if (shown === key) shown = undefined;
  }

  const total = $derived(segments.reduce((sum, segment) => sum + Math.abs(segment.value), 0));
</script>

<Tooltip.Provider delayDuration={0}>
  <div class="flex h-3 gap-0.5" aria-hidden="true">
    {#each segments as segment (segment.key)}
      <Tooltip.Root bind:open={() => active === segment.key, () => {}} disableCloseOnTriggerClick>
        <Tooltip.Trigger
          tabindex={-1}
          onclick={() => show(segment.key)}
          onpointerenter={(event) => enter(event, segment.key)}
          onpointerleave={leave}
          class={[
            "relative basis-0 rounded-sm transition-[flex-grow,opacity] duration-300",
            // The bar is too thin to tap, so touch screens get a taller tap area.
            "after:absolute after:inset-x-0 pointer-coarse:after:-inset-y-3",
            active !== undefined && active !== segment.key && "opacity-50",
            segment.value !== 0 && "min-w-1",
            segment.color,
          ]}
          style="flex-grow: {Math.abs(segment.value) / (total || 1)}" />
        <Tooltip.Portal>
          <Tooltip.Content
            class="z-50 pb-2"
            onInteractOutside={() => dismiss(segment.key)}
            onpointerenter={(event) => enter(event, segment.key)}
            onpointerleave={leave}>
            {@render tooltip(segment)}
          </Tooltip.Content>
        </Tooltip.Portal>
      </Tooltip.Root>
    {/each}
  </div>
</Tooltip.Provider>
