<script lang="ts">
  import EntityOtherName from "$lib/components/EntityOtherName.svelte";
  import Highlighted from "$lib/components/Highlighted.svelte";
  import {
    fetchEntityNames,
    MAX_ENTITY_FILTER_LENGTH,
    MAX_ENTITY_FILTERS,
    searchEntities,
  } from "$lib";
  import type { EntityName, EntityRole, SearchedEntity } from "$lib/types/api";
  import { Building } from "@lucide/svelte";
  import FilterCheckmark from "./FilterCheckmark.svelte";
  import FilterSelect, { resultsText } from "./FilterSelect.svelte";

  let {
    value = $bindable(),
    role,
    labelContent,
    descriptionContent,
    placeholder,
  }: {
    value: string[] | undefined;
    role: EntityRole;
    labelContent: string;
    descriptionContent: string;
    placeholder: string;
  } = $props();

  const SEARCH_DELAY_MS = 250;

  type Results = { query: string; hits: SearchedEntity[]; total: number; failed: boolean };

  let query = $state("");
  let results = $state.raw<Results>();
  let entities = $state<Record<string, EntityName>>({});

  const text = $derived(query.trim());
  const selected = $derived(value ?? []);
  const hits = $derived(results?.hits ?? []);
  const searching = $derived(results?.query !== text);
  const full = $derived(selected.length >= MAX_ENTITY_FILTERS);

  const rows = $derived.by(() => {
    const rows: { id: string; hit?: SearchedEntity }[] = hits.map((hit) => ({ id: hit.id, hit }));
    // The text can also be used as the exact name of an entity without an id
    if (text && !hits.some((hit) => hit.id === text)) rows.push({ id: text });
    return rows.map((row) => ({
      ...row,
      state: selected.includes(row.id) ? ("selected" as const) : ("unselected" as const),
    }));
  });

  const statusText = $derived.by(() => {
    if (full) return `Máximo de ${MAX_ENTITY_FILTERS} entidades selecionadas`;
    if (!results || searching) return "A pesquisar entidades...";
    if (results.failed) return "Não foi possível pesquisar as entidades.";
    if (!text) return "Escreva o nome ou NIF para pesquisar";
    return resultsText(hits.length, results.total);
  });

  $effect(() => {
    if (!searching) return;
    const timeout = setTimeout(search, SEARCH_DELAY_MS, text);
    return () => clearTimeout(timeout);
  });

  async function search(query: string) {
    const result = await searchEntities({
      query,
      sort: { field: `${role}Amount`, direction: "descending" },
    });
    if (query !== text) return;
    if (!result.ok) console.error("Failed to search entities:", result.message);
    const { hits, total } = result.ok ? result.data : { hits: [], total: 0 };
    results = { query, hits, total, failed: !result.ok };
    for (const hit of hits) entities[hit.id] = hit;
  }

  // The URL only has the ids
  $effect(() => {
    const unnamed = selected.filter((id) => !entities[id]);
    if (unnamed.length > 0) loadNames(unnamed);
  });

  async function loadNames(ids: string[]) {
    const result = await fetchEntityNames(ids);
    if (!result.ok) return console.error("Failed to load entity names:", result.message);
    for (const entity of result.data) entities[entity.id] = entity;
  }

  function toggle(id: string) {
    if (selected.includes(id)) return selected.filter((other) => other !== id);
    return full ? selected : [...selected, id];
  }

  function chipLabel(id: string) {
    const entity = entities[id];
    if (!entity) return id;
    return entity.nif ? `${entity.name} (NIF ${entity.nif})` : entity.name;
  }
</script>

<!-- While searching, the rows are still from the previous query, so none is highlighted -->
<FilterSelect
  bind:value
  bind:query
  {rows}
  defaultId={searching ? undefined : rows[0]?.id}
  {toggle}
  {labelContent}
  {descriptionContent}
  IconComponent={Building}
  {placeholder}
  maxlength={MAX_ENTITY_FILTER_LENGTH}
  {statusText}
  {chipLabel}>
  {#snippet chip(id)}
    {@const entity = entities[id]}
    <span class="max-w-64 truncate">{entity?.name ?? id}</span>
    {#if entity?.nif}
      <span class="text-muted-foreground shrink-0 font-normal tabular-nums">{entity.nif}</span>
    {/if}
  {/snippet}
  {#snippet row({ id, hit, state })}
    <FilterCheckmark {state} />
    <div class="min-w-0 wrap-anywhere">
      {#if hit}
        <Highlighted content={hit.name} ranges={hit.matchingRanges.name} />
        <span class="text-muted-foreground text-xs tabular-nums">
          {#if hit.nif}
            NIF <Highlighted content={hit.nif} ranges={hit.matchingRanges.nif} />
          {:else}
            NIF não divulgado
          {/if}
        </span>
        <EntityOtherName entity={hit} />
      {:else}
        Usar <span class="font-medium">"{id}"</span> como nome exato
      {/if}
    </div>
  {/snippet}
</FilterSelect>
