<script lang="ts">
  import Card from "$lib/components/Card.svelte";
  import { cn } from "$lib/utils";
  import type { LucideIcon } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  const {
    icon: Icon,
    title,
    class: className,
    info,
    subtitle,
    actions,
    children,
  }: {
    icon: LucideIcon;
    title: string;
    class?: string;
    info?: Snippet;
    subtitle?: Snippet;
    actions: Snippet;
    children: Snippet;
  } = $props();
</script>

<Card class={cn("space-y-4", className)}>
  <div class="flex flex-wrap items-center justify-between gap-2">
    <div class="space-y-1">
      <h2 class="flex items-center gap-2 font-semibold">
        <Icon class="size-4" />
        {title}
        {@render info?.()}
      </h2>
      {@render subtitle?.()}
    </div>
    {@render actions()}
  </div>
  {@render children()}
</Card>
