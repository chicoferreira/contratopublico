<script lang="ts">
  import { DropdownMenu as DropdownMenuPrimitive } from "bits-ui";
  import { Check, type LucideIcon } from "@lucide/svelte";
  import { cn } from "$lib/utils.js";

  let {
    value,
    Icon,
    label,
    nested = false,
  }: { value: string; Icon: LucideIcon; label: string; nested?: boolean } = $props();
</script>

<DropdownMenuPrimitive.RadioItem
  {value}
  closeOnSelect={false}
  class={cn(
    "group data-highlighted:bg-accent flex cursor-pointer items-center gap-2 rounded-sm px-2 py-1.5 text-sm outline-hidden select-none data-[state=checked]:font-semibold",
    nested &&
      "text-muted-foreground data-highlighted:text-foreground data-[state=checked]:text-foreground pl-8",
  )}>
  {#snippet children({ checked })}
    <Icon
      class="text-muted-foreground group-data-highlighted:text-foreground group-data-[state=checked]:text-foreground size-4" />
    {label}
    {#if checked}
      <Check class="ml-auto size-4" />
    {/if}
  {/snippet}
</DropdownMenuPrimitive.RadioItem>
