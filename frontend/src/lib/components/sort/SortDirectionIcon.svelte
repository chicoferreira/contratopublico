<script lang="ts" module>
  import type { Sort } from "$lib/types/api";

  export const DIRECTION_LABELS: Record<Sort.Direction, string> = {
    ascending: "Ascendente",
    descending: "Descendente",
  };
</script>

<script lang="ts">
  import { ArrowDownWideNarrow } from "@lucide/svelte";
  import { cn } from "$lib/utils.js";

  let { direction }: { direction: Sort.Direction } = $props();
</script>

<!-- Flipped vertically, this icon is exactly ArrowUpNarrowWide, so the direction change can animate -->
<ArrowDownWideNarrow
  class={cn("transition-transform duration-300", direction === "ascending" && "-scale-y-100")} />
