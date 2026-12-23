<script lang="ts">
  import type { SelectionState } from "$lib/tree";
  import { cn } from "$lib/utils.js";
  import { Check, Minus } from "@lucide/svelte";

  let { state }: { state: SelectionState } = $props();
</script>

<span
  class={cn(
    "border-input text-primary-foreground mt-0.5 grid size-4 shrink-0 place-items-center rounded-[4px] border shadow-xs",
    state !== "unselected" && "bg-primary border-primary",
    state === "covered" && "opacity-50",
  )}>
  {#if state === "partial"}
    <Minus class="size-3.5" />
  {:else if state !== "unselected"}
    <Check class="size-3.5" />
  {/if}
</span>
