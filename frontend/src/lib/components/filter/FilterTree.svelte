<script lang="ts">
  import { toggleSelection, treeRows, type Tree, type TreeNode, type TreeRow } from "$lib/tree";
  import { cn, formatNumber } from "$lib/utils.js";
  import { ChevronRight } from "@lucide/svelte";
  import { onMount, untrack, type Component, type Snippet } from "svelte";
  import { SvelteSet } from "svelte/reactivity";
  import FilterCheckmark from "./FilterCheckmark.svelte";
  import FilterSelect, { resultsText, type InputKeyEvent } from "./FilterSelect.svelte";

  let {
    value = $bindable(),
    max,
    load,
    search,
    labelContent,
    descriptionContent,
    IconComponent,
    placeholder,
    countLabel,
    loadingText,
    errorText,
    emptyText,
    initiallyExpanded = [],
    nodeLabel = (node) => node.id,
    row: nodeContent,
    chip: nodeChip,
  }: {
    value: string[] | undefined;
    max: number;
    load: () => Promise<Tree | undefined>;
    search: (tree: Tree, query: string) => TreeNode[];
    labelContent: string;
    descriptionContent: string;
    IconComponent: Component;
    placeholder: string;
    countLabel: string;
    loadingText: string;
    errorText: string;
    emptyText: string;
    initiallyExpanded?: string[];
    nodeLabel?: (node: TreeNode) => string;
    row: Snippet<[node: TreeNode, query: string, matched: boolean]>;
    chip: Snippet<[id: string, node: TreeNode | undefined, loading: boolean]>;
  } = $props();

  const RESULT_LIMIT = 60;

  let tree = $state.raw<Tree>();
  let loadError = $state(false);
  let query = $state("");
  let animate = $state(false);
  const expanded = new SvelteSet(untrack(() => initiallyExpanded));
  const toggledWhileSearching = new SvelteSet<string>();

  onMount(async () => {
    tree = await load();
    loadError = !tree;
  });

  const selected = $derived(value ?? []);
  const matches = $derived(tree && query.trim() ? search(tree, query) : undefined);
  const toggled = $derived(matches ? toggledWhileSearching : expanded);
  const rows = $derived(
    tree ? treeRows(tree, matches?.slice(0, RESULT_LIMIT), toggled, selected) : [],
  );

  const statusText = $derived.by(() => {
    if (loadError) return errorText;
    if (!tree) return loadingText;
    if (!matches) return `${formatNumber(tree.nodes.size)} ${countLabel}`;
    if (matches.length === 0) return emptyText;
    return resultsText(RESULT_LIMIT, matches.length);
  });

  function setQuery(text: string) {
    query = text;
    animate = false;
    toggledWhileSearching.clear();
  }

  function toggleExpanded(id: string) {
    animate = true;
    if (!toggled.delete(id)) toggled.add(id);
  }

  function onRowKey(e: InputKeyEvent, row: TreeRow) {
    const opens = e.key === "ArrowRight" && row.expanded !== undefined;
    const closes = e.key === "ArrowLeft";
    const caretAtEnd = e.currentTarget.selectionStart === query.length;
    if (!caretAtEnd || !(opens || closes)) return;

    if (opens && row.expanded) return row.children[0].id;
    if (closes && !row.expanded) return row.node.parent?.id ?? row.id;
    toggleExpanded(row.id);
    return row.id;
  }
</script>

<FilterSelect
  bind:value
  bind:query={() => query, setQuery}
  {rows}
  defaultId={matches?.[0]?.id ?? rows[0]?.id}
  toggle={(id) => toggleSelection(tree, id, selected, max)}
  {onRowKey}
  {animate}
  {labelContent}
  {descriptionContent}
  {IconComponent}
  {placeholder}
  {statusText}
  chipLabel={(id) => {
    const node = tree?.nodes.get(id);
    return node ? nodeLabel(node) : id;
  }}>
  {#snippet chip(id)}
    {@render nodeChip(id, tree?.nodes.get(id), !tree && !loadError)}
  {/snippet}
  {#snippet row({ id, node, expanded, matched, state })}
    {#if expanded !== undefined}
      <button
        type="button"
        tabindex="-1"
        aria-label="{expanded ? 'Recolher' : 'Expandir'} {nodeLabel(node)}"
        class="text-muted-foreground hover:bg-foreground/10 hover:text-foreground grid size-5 shrink-0 cursor-pointer place-items-center rounded-sm"
        onclick={(e) => {
          e.stopPropagation();
          toggleExpanded(id);
        }}>
        <ChevronRight
          class={cn("size-4 transition-transform duration-200", expanded && "rotate-90")} />
      </button>
    {:else}
      <span class="size-5 shrink-0"></span>
    {/if}
    <FilterCheckmark {state} />
    <span class={cn("min-w-0", matches && !matched && "text-muted-foreground")}>
      {@render nodeContent(node, query, matched)}
    </span>
  {/snippet}
</FilterSelect>
