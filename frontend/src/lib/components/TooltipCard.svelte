<script lang="ts">
  import type { Snippet } from "svelte";

  const {
    label,
    color,
    children,
  }: {
    label: string;
    color?: string;
    children: Snippet;
  } = $props();
</script>

<div
  class="bg-popover text-muted-foreground max-w-xs rounded-md border px-4 py-3 text-xs tabular-nums shadow-md">
  <div class="flex items-center gap-1.5 font-medium">
    {#if color}
      <span class={["size-2 shrink-0 rounded-full", color]}></span>
    {/if}
    {label}
  </div>
  {@render children()}
</div>
