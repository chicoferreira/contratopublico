<script lang="ts">
  import { cn } from "$lib/utils";
  import { ExternalLink } from "@lucide/svelte";
  import type { Snippet } from "svelte";

  interface Props {
    url: string;
    title?: string;
    class?: string;
    showIcon?: boolean;
    children?: Snippet;
  }

  let { url, title, class: extraClasses = "", showIcon = true, children }: Props = $props();
</script>

<a
  href={url}
  target={"_blank"}
  rel={"noopener noreferrer"}
  class="group w-fit shrink-0 cursor-pointer transition-opacity hover:opacity-80"
  {title}>
  <span class={cn("text-link text-sm transition-colors group-hover:underline", extraClasses)}>
    {@render children?.()}
  </span>
  {#if showIcon}
    <ExternalLink
      size={15}
      class={cn("text-link ml-0.5 inline align-[-0.125em] transition-colors", extraClasses)} />
  {/if}
</a>
