<script lang="ts" generics="T extends { count?: number }">
  import type { Snippet } from "svelte";
  import InfoPopover from "$lib/components/InfoPopover.svelte";
  import { formatContracts } from "$lib/utils";

  const {
    title,
    description,
    items,
    key,
    label,
  }: {
    title: string;
    description: string;
    items: T[];
    key: (item: T) => string | number;
    label: Snippet<[T]>;
  } = $props();
</script>

<InfoPopover {title}>
  <p>{description}</p>
  <ul class="bg-muted/50 max-h-80 overflow-y-auto rounded-md border px-3 py-1">
    {#each items as item (key(item))}
      <li class="flex items-baseline justify-between gap-4 py-1">
        <span class="text-foreground leading-snug font-semibold">{@render label(item)}</span>
        {#if item.count !== undefined}
          <span class="shrink-0 text-xs tabular-nums">
            {formatContracts(item.count)}
          </span>
        {/if}
      </li>
    {/each}
  </ul>
</InfoPopover>
