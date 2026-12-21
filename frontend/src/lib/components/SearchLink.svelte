<script lang="ts">
  import { cn } from "$lib/utils";
  import type { Snippet } from "svelte";

  const {
    href,
    class: className,
    children,
  }: { href: string; class?: string; children: Snippet } = $props();
</script>

<a
  {href}
  title="Ver na pesquisa"
  class={cn(
    "hover:text-foreground decoration-muted-foreground/50 underline underline-offset-3 transition-colors hover:decoration-current",
    className,
  )}>
  {@render children()}
</a>
