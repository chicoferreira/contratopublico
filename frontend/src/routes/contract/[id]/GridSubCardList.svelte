<script lang="ts" generics="T">
  import type { Snippet } from "svelte";

  const {
    title,
    elements,
    renderElement,
    children,
  }: {
    title?: string;
    elements: T[];
    renderElement: (elem: T) => any;
    children?: Snippet;
  } = $props();
</script>

<div class="space-y-2">
  {#if title}
    <p class="text-muted-foreground text-xs font-semibold uppercase">
      {title}
      {#if elements.length > 1}
        ({elements.length})
      {/if}
    </p>
  {/if}
  {#if elements.length}
    <div class="space-y-2">
      {#each elements as elem}
        {@render renderElement(elem)}
      {/each}
    </div>
  {:else}
    <p class="text-muted-foreground text-sm">{@render children?.()}</p>
  {/if}
</div>
