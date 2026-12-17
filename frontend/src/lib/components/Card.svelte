<script lang="ts">
  import type { Snippet } from "svelte";
  import { cn } from "$lib/utils";

  let { class: className, children }: { class?: string; children: Snippet } = $props();
</script>

<div class={cn("bg-card rounded-lg border px-5 py-4 break-words shadow-sm", className)}>
  {@render children()}
</div>
