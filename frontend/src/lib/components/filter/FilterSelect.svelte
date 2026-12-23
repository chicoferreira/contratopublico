<script module lang="ts">
  import type { SelectionState } from "$lib/tree";
  import { formatNumber } from "$lib/utils.js";

  /** `expanded` and `children` are only for the rows of a tree. */
  type FilterRow<Row> = {
    id: string;
    state: SelectionState;
    expanded?: boolean;
    children?: Row[];
  };

  export type InputKeyEvent = KeyboardEvent & { currentTarget: HTMLInputElement };

  export function resultsText(shown: number, total: number) {
    const count = `${formatNumber(total)} ${total === 1 ? "resultado" : "resultados"}`;
    if (total <= shown) return count;
    return `A mostrar ${shown} de ${count}, escreve mais para filtrar`;
  }
</script>

<script lang="ts" generics="Row extends FilterRow<Row>">
  import * as Popover from "$lib/components/ui/popover/index.js";
  import { buttonVariants } from "$lib/components/ui/button/index.js";
  import { cn } from "$lib/utils.js";
  import { ChevronDown } from "@lucide/svelte";
  import type { Component, Snippet } from "svelte";
  import type { HTMLInputAttributes } from "svelte/elements";
  import { blur, slide } from "svelte/transition";
  import FilterChip from "./FilterChip.svelte";
  import FilterField from "./FilterField.svelte";

  let {
    value = $bindable(),
    query = $bindable(),
    rows,
    defaultId,
    toggle,
    onRowKey,
    animate = false,
    labelContent,
    descriptionContent,
    IconComponent,
    statusText,
    chipLabel,
    chip,
    row: rowContent,
    ...inputProps
  }: {
    value: string[] | undefined;
    query: string;
    rows: Row[];
    /** The row that is highlighted until the user moves to another one. */
    defaultId: string | undefined;
    /** Returns the new selection. */
    toggle: (id: string) => string[];
    /** Returns the id of the row to move to, if it handled the key. */
    onRowKey?: (e: InputKeyEvent, row: Row) => string | undefined;
    animate?: boolean;
    labelContent: string;
    descriptionContent: string;
    IconComponent: Component;
    statusText: string;
    chipLabel: (id: string) => string;
    chip: Snippet<[id: string]>;
    row: Snippet<[row: Row]>;
  } & Pick<HTMLInputAttributes, "placeholder" | "maxlength"> = $props();

  const listId = $props.id();
  const rowId = (id: string) => `${listId}-${id}`;

  let open = $state(false);
  let highlightedId = $state<string>();
  let field = $state<HTMLElement>();
  let list = $state<HTMLElement>();

  const selected = $derived(value ?? []);
  const isTree = $derived(rows.some((row) => row.expanded !== undefined));
  const visibleRows = $derived(flatten(rows));
  const activeRow = $derived(
    visibleRows.find((row) => row.id === highlightedId) ??
      visibleRows.find((row) => row.id === defaultId),
  );

  $effect(() => {
    if (!list || !activeRow || highlightedId !== undefined) return;
    const element = document.getElementById(rowId(activeRow.id));
    // Not scrollIntoView, which would also scroll the page while typing
    if (element) list.scrollTop = element.offsetTop - list.clientHeight / 2;
  });

  function flatten(rows: Row[]): Row[] {
    return rows.flatMap((row) => [row, ...flatten(row.children ?? [])]);
  }

  function setSelected(ids: string[]) {
    value = ids.length > 0 ? ids : undefined;
  }

  function setQuery(text: string) {
    query = text;
    highlightedId = undefined;
    open = true;
  }

  function moveTo(id: string) {
    highlightedId = id;
    document.getElementById(rowId(id))?.scrollIntoView({ block: "nearest" });
  }

  function moveBy(step: number) {
    const { length } = visibleRows;
    if (length === 0) return;
    const next = visibleRows.findIndex((row) => row === activeRow) + step;
    moveTo(visibleRows[(next + length) % length].id);
  }

  function onkeydown(e: InputKeyEvent) {
    const target = open && activeRow ? onRowKey?.(e, activeRow) : undefined;
    if (target !== undefined) moveTo(target);
    else if (!open && ["ArrowDown", "ArrowUp", "Enter"].includes(e.key)) open = true;
    else if (e.key === "ArrowDown") moveBy(1);
    else if (e.key === "ArrowUp") moveBy(-1);
    else if (e.key === "Enter") activeRow && setSelected(toggle(activeRow.id));
    else if (e.key === "Backspace" && !query) setSelected(selected.slice(0, -1));
    else if (e.key === "Escape" && query) setQuery("");
    else if (e.key === "Escape" && open) open = false;
    else return;
    e.preventDefault();
  }

  function highlight(row: Row) {
    // Rows that are sliding out still get mouse events
    if (visibleRows.includes(row)) highlightedId = row.id;
  }

  function onInteractOutside(e: PointerEvent) {
    if (field?.contains(e.target as Node)) e.preventDefault();
  }
</script>

{#snippet branch(rows: Row[], level: number)}
  {#each rows as row (row.id)}
    <!-- svelte-ignore a11y_click_events_have_key_events (keys are handled by the input) -->
    <div
      id={rowId(row.id)}
      role={isTree ? "treeitem" : "option"}
      tabindex="-1"
      aria-level={isTree ? level : undefined}
      aria-expanded={row.expanded}
      aria-selected={row.state === "selected" || row.state === "covered"}
      class={cn(
        "flex cursor-pointer items-start gap-2 rounded-sm px-2 py-1.5",
        row === activeRow && "bg-accent text-accent-foreground",
      )}
      onclick={() => setSelected(toggle(row.id))}
      onmousemove={() => highlight(row)}>
      {@render rowContent(row)}
    </div>
    {#if row.expanded}
      <div role="group" transition:slide={{ duration: animate ? 200 : 0 }}>
        <div
          class="border-muted-foreground/35 ml-4.5 border-l pl-1"
          transition:blur={{ duration: animate ? 200 : 0 }}>
          {@render branch(row.children ?? [], level + 1)}
        </div>
      </div>
    {/if}
  {/each}
{/snippet}

<FilterField
  {labelContent}
  {descriptionContent}
  active={selected.length > 0}
  onClear={() => (value = undefined)}>
  {#snippet children(id)}
    <Popover.Root bind:open>
      <div
        bind:this={field}
        class={cn(
          buttonVariants({ variant: "outline" }),
          "h-auto min-h-9 w-full cursor-text flex-wrap justify-start py-1.5 font-normal",
          "focus-within:border-ring focus-within:ring-ring/50 focus-within:ring-[3px]",
        )}>
        <IconComponent class="text-muted-foreground" />
        {#each selected as id (id)}
          <FilterChip
            label={chipLabel(id)}
            onRemove={() => setSelected(selected.filter((other) => other !== id))}>
            {@render chip(id)}
          </FilterChip>
        {/each}
        <input
          {...inputProps}
          {id}
          role="combobox"
          aria-expanded={open}
          aria-controls={listId}
          aria-activedescendant={open && activeRow ? rowId(activeRow.id) : undefined}
          autocomplete="off"
          class="placeholder:text-muted-foreground min-w-32 flex-1 bg-transparent text-ellipsis outline-none"
          value={query}
          oninput={(e) => setQuery(e.currentTarget.value)}
          onclick={() => (open = true)}
          onblur={() => (open = false)}
          {onkeydown} />
        <ChevronDown class="ml-auto opacity-50" />
      </div>
      <Popover.Content
        customAnchor={field}
        align="start"
        avoidCollisions={false}
        trapFocus={false}
        onOpenAutoFocus={(e) => e.preventDefault()}
        onCloseAutoFocus={(e) => e.preventDefault()}
        onEscapeKeydown={(e) => e.preventDefault()}
        {onInteractOutside}
        onmousedown={(e) => e.preventDefault()}
        class="w-(--bits-popover-anchor-width) space-y-0 p-0">
        <div class="text-muted-foreground border-b px-3 py-2 text-xs">{statusText}</div>
        <div
          bind:this={list}
          id={listId}
          role={isTree ? "tree" : "listbox"}
          aria-label={labelContent}
          aria-multiselectable="true"
          class="relative max-h-80 overflow-y-auto p-1">
          {@render branch(rows, 1)}
        </div>
      </Popover.Content>
    </Popover.Root>
  {/snippet}
</FilterField>
