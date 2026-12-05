<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  const {
    icon: Icon,
    title,
    value,
    detail,
    children,
  }: {
    icon: LucideIcon;
    title: string;
    value?: string;
    detail?: string;
    children?: Snippet;
  } = $props();
</script>

<div class="bg-card rounded-lg border px-5 py-4 break-words shadow-sm">
  <div class="text-muted-foreground flex items-center gap-2 text-sm font-semibold uppercase">
    <Icon class="size-4" />
    {title}
  </div>
  {#if children}
    {@render children()}
  {:else}
    <p class="text-2xl font-semibold">{value}</p>
    <p class="text-muted-foreground mt-0.5 text-xs">{detail}</p>
  {/if}
</div>
