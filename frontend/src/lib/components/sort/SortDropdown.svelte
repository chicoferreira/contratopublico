<script lang="ts" generics="F extends string">
  import * as DropdownMenu from "$lib/components/ui/dropdown-menu/index.js";
  import { buttonVariants } from "$lib/components/ui/button/index.js";
  import { ChevronDown } from "@lucide/svelte";
  import type { Sort } from "$lib/types/api";
  import type { Snippet } from "svelte";
  import SortDirectionIcon, { DIRECTION_LABELS } from "./SortDirectionIcon.svelte";
  import SortMenuHeader from "./SortMenuHeader.svelte";
  import AnimatedLabel from "$lib/components/AnimatedLabel.svelte";

  let {
    sortBy = $bindable(),
    labels,
    children,
  }: { sortBy: Sort.SortBy<F>; labels: Record<F, string>; children: Snippet } = $props();
</script>

<DropdownMenu.Root>
  <DropdownMenu.Trigger
    class={buttonVariants({ variant: "outline", class: "max-w-full" })}
    aria-label="Ordenar por {labels[sortBy.field]}, {DIRECTION_LABELS[sortBy.direction]}">
    <SortDirectionIcon direction={sortBy.direction} />
    <span class="flex min-w-0 items-center">
      <span class="text-muted-foreground font-normal">Ordenar por&nbsp;</span>
      <AnimatedLabel key={labels[sortBy.field]}>{labels[sortBy.field]}</AnimatedLabel>
    </span>
    <ChevronDown class="opacity-50" />
  </DropdownMenu.Trigger>

  <DropdownMenu.Content align="start">
    <SortMenuHeader
      bind:direction={() => sortBy.direction, (direction) => (sortBy = { ...sortBy, direction })} />
    <DropdownMenu.RadioGroup
      bind:value={() => sortBy.field, (field) => (sortBy = { ...sortBy, field: field as F })}>
      {@render children()}
    </DropdownMenu.RadioGroup>
  </DropdownMenu.Content>
</DropdownMenu.Root>
