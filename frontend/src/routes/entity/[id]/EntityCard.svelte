<script lang="ts">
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

<div class={cn("bg-card space-y-4 rounded-lg border px-5 py-4 shadow-sm", className)}>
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
</div>
