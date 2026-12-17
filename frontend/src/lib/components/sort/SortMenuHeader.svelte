<script lang="ts">
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu/index.js";
  import * as Tabs from "$lib/components/ui/tabs/index.js";
  import { Sort } from "$lib/types/api";
  import SortDirectionIcon, { DIRECTION_LABELS } from "./SortDirectionIcon.svelte";

  let { direction = $bindable() }: { direction: Sort.Direction } = $props();
</script>

<div class="flex items-center justify-between gap-4 pr-1">
  <DropdownMenu.Label>Ordenar por</DropdownMenu.Label>
  <Tabs.Root bind:value={direction}>
    <Tabs.List>
      {#each Sort.directions as option (option)}
        <Tabs.Trigger value={option} title={DIRECTION_LABELS[option]}>
          <SortDirectionIcon direction={option} />
          <span class="max-sm:sr-only">{DIRECTION_LABELS[option]}</span>
        </Tabs.Trigger>
      {/each}
    </Tabs.List>
  </Tabs.Root>
</div>
<DropdownMenu.Separator />
