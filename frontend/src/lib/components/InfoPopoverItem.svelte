<script lang="ts">
  import type { Component, Snippet } from "svelte";
  import { cn } from "$lib/utils";

  let {
    icon: Icon,
    iconClass,
    title,
    children,
  }: { icon?: Component; iconClass?: string; title: Snippet; children: Snippet } = $props();
</script>

<div class="bg-muted/50 space-y-0.5 rounded-md border px-3 py-2">
  <div class="text-foreground flex items-center gap-1.5 font-semibold">
    {#if Icon}
      <Icon class={cn("size-4", iconClass)} aria-hidden="true" />
    {/if}
    {@render title()}
  </div>
  <div class="space-y-1.5">{@render children()}</div>
</div>
