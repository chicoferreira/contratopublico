<script lang="ts" generics="T">
  import type { Snippet } from "svelte";
  import GridCardTitle from "./GridCardTitle.svelte";
  import GridSubCardList from "./GridSubCardList.svelte";
  const {
    title,
    icon,
    elements,
    renderElement,
    children,
  }: {
    title?: string;
    icon?: any;
    elements: T[];
    renderElement: (elem: T) => any;
    children?: Snippet;
  } = $props();
</script>

<GridCardTitle title={elements.length <= 1 ? title : `${title} (${elements.length})`} {icon}>
  <GridSubCardList {elements} {renderElement} {children} />
</GridCardTitle>
