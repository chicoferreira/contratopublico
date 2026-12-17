<script lang="ts">
  import { Badge } from "$lib/components/ui/badge/index.js";
  import { X } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  let { label, onRemove, children }: { label: string; onRemove: () => void; children: Snippet } =
    $props();
</script>

<Badge
  variant="secondary"
  title={label}
  class="border-border hover:bg-accent relative h-6 max-w-full cursor-default pr-1 transition-colors">
  {@render children()}
  <button
    type="button"
    aria-label="Remover {label}"
    class="relative cursor-pointer opacity-60 hover:opacity-100"
    onclick={onRemove}>
    <X class="size-3" />
  </button>
</Badge>
