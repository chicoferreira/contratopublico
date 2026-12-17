<script lang="ts">
  import { buttonVariants } from "$lib/components/ui/button";
  import AnimatedLabel from "$lib/components/AnimatedLabel.svelte";
  import NewBadge from "$lib/components/NewBadge.svelte";
  import type { Filters } from "$lib/types/api";
  import { ChevronDown, Funnel } from "@lucide/svelte";

  let { filtersOpen = $bindable(), filters }: { filtersOpen: boolean; filters: Filters } = $props();

  // In the order of the filters panel, with each min and max pair as one filter
  const FILTERS: [string, (keyof Filters)[]][] = [
    ["Identificador", ["minId", "maxId"]],
    ["Publicação", ["startPublicationDate", "endPublicationDate"]],
    ["Assinatura", ["startSigningDate", "endSigningDate"]],
    ["Preço", ["minPrice", "maxPrice"]],
    ["Contratante", ["contracting"]],
    ["Contratada", ["contracted"]],
    ["Local", ["locations"]],
    ["Tipo de Contrato", ["contractTypes"]],
    ["Procedimento", ["procedureTypes"]],
    ["CPV", ["cpvs"]],
  ];
  const MAX_LISTED = 3;

  const isSet = (value: unknown) =>
    value != null && value !== "" && !(Array.isArray(value) && value.length === 0);

  const active = $derived(
    FILTERS.filter(([, keys]) => keys.some((key) => isSet(filters[key]))).map(([label]) => label),
  );
  // Joined as "A, B e C" or, past MAX_LISTED, "A, B e mais N", with the connectors muted
  const parts = $derived.by(() => {
    const listed = active.length > MAX_LISTED ? active.slice(0, MAX_LISTED - 1) : active;
    const rest = active.length - listed.length;
    const parts = listed.flatMap((label, i) => {
      if (i === 0) return [{ text: label }];
      const last = i === listed.length - 1 && !rest;
      return [{ text: last ? " e " : ", ", muted: true }, { text: label }];
    });
    if (rest) parts.push({ text: ` e mais ${rest}`, muted: true });
    return parts;
  });
</script>

<button
  type="button"
  class={buttonVariants({ variant: "outline", class: "max-w-full" })}
  onclick={() => (filtersOpen = !filtersOpen)}>
  <Funnel />
  <span class="flex min-w-0 items-center">
    <AnimatedLabel key={active.length > 0}>
      {#if active.length > 0}
        <span class="text-muted-foreground font-normal max-sm:hidden">A filtrar por&nbsp;</span>
      {/if}
    </AnimatedLabel>
    <AnimatedLabel key={active.join()}>
      {#if active.length === 0}
        Filtros
      {:else}
        {#each parts as part, i (i)}
          <span class={[part.muted && "text-muted-foreground font-normal"]}>{part.text}</span>
        {/each}
      {/if}
    </AnimatedLabel>
  </span>
  <NewBadge addedDate="2026-11-22" link={false} />
  <ChevronDown class="opacity-50" />
</button>
