<script lang="ts">
  import { ExternalLink } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  let { href, label, children }: { href: string; label?: string; children: Snippet } = $props();
</script>

<a
  class="text-base-content group block min-w-0 text-lg leading-tight font-semibold text-pretty wrap-anywhere"
  {href}
  title={label}
  aria-label={label}>
  <span class="min-w-0 group-hover:underline">{@render children()}</span>
  <ExternalLink
    aria-hidden="true"
    class="text-muted-foreground/80 group-hover:text-primary inline h-4 w-4 align-[-0.125em] transition-colors" />
</a>
