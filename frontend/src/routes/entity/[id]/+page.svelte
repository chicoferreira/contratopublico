<script lang="ts">
  import ErrorDisplay from "$lib/components/ErrorDisplay.svelte";
  import HeadMeta from "$lib/components/HeadMeta.svelte";
  import Link from "$lib/components/Link.svelte";
  import SlowDown from "$lib/components/SlowDown.svelte";
  import { DEFAULT_DESCRIPTION, SITE_NAME } from "$lib/meta";
  import type { EntityRole } from "$lib/types/api";
  import { sumStatistics } from "./statistics";
  import EntityContracts from "./EntityContracts.svelte";
  import EntityContractTypes from "./EntityContractTypes.svelte";
  import EntityCounterparties from "./EntityCounterparties.svelte";
  import EntityHeader from "./EntityHeader.svelte";
  import EntityHistoryChart from "./EntityHistoryChart.svelte";
  import EntityProcedureTypes from "./EntityProcedureTypes.svelte";
  import EntityRoleTabs from "./EntityRoleTabs.svelte";
  import EntitySummary from "./EntitySummary.svelte";

  const { data, params } = $props();
  const entity = $derived(data.entity);

  const contractingCount = $derived(sumStatistics(entity?.contracting?.daily ?? []).count);
  const contractedCount = $derived(sumStatistics(entity?.contracted?.daily ?? []).count);

  let role = $derived<EntityRole>(
    contractingCount >= contractedCount ? "contracting" : "contracted",
  );
  const stats = $derived(entity?.[role]);

  const total = $derived(sumStatistics(stats?.daily ?? []));
</script>

{#if entity}
  <HeadMeta
    title="{SITE_NAME} - {entity.name}"
    description="Contratos públicos de {entity.name}{entity.nif ? ` (NIF ${entity.nif})` : ''}" />
{:else}
  <HeadMeta title="{SITE_NAME} - Não encontrado" description={DEFAULT_DESCRIPTION} />
{/if}

{#if data.rateLimited}
  <SlowDown />
{:else if data.error}
  <ErrorDisplay message={data.error} />
{:else if entity}
  <div class="space-y-4">
    <div class="space-y-2">
      <EntityHeader {entity} />
      <EntityRoleTabs bind:role {contractingCount} {contractedCount} />
    </div>
    {#if stats}
      <EntitySummary
        {total}
        {role}
        amountRank={stats.amountRank}
        biggestContract={stats.biggestContracts[0]}
        counterpartyTotal={stats.counterpartyTotal} />
      {#key role}
        <EntityHistoryChart daily={stats.daily} {role} entityId={params.id} />
        <div class="grid grid-cols-1 items-start gap-4 lg:grid-cols-2">
          <EntityProcedureTypes
            procedureTypes={stats.procedureTypes}
            {total}
            {role}
            entityId={params.id} />
          <EntityContractTypes
            contractTypes={stats.contractTypes}
            {total}
            {role}
            entityId={params.id} />
        </div>
        <EntityCounterparties
          biggestCounterparties={stats.biggestCounterparties}
          frequentCounterparties={stats.frequentCounterparties}
          counterpartyTotal={stats.counterpartyTotal}
          {total}
          {role}
          entityId={params.id} />
        <EntityContracts
          biggestContracts={stats.biggestContracts}
          recentContracts={stats.recentContracts}
          {role}
          entityId={params.id}
          count={total.count} />
      {/key}
    {/if}
    <div class="text-muted-foreground space-y-1 text-xs">
      <p>
        Os valores desta página são calculados a partir dos contratos publicados no
        <Link url="https://www.base.gov.pt/base4" class="text-xs" showIcon={false}
          >Portal BASE</Link>
        e na
        <Link url="https://www.base.gov.pt/APIBase2V2" class="text-xs" showIcon={false}
          >API BASE</Link
        >.
      </p>
      <p>
        Os montantes apresentados têm em conta o valor contratual inicial de cada contrato, sem
        alterações posteriores. Como o Portal BASE não indica quanto recebe cada entidade, um
        contrato de 100 000 € adjudicado a duas empresas conta 100 000 € para cada uma.
      </p>
      <p>
        Os contratos são agrupados pelo NIF indicado em cada um ou pelo identificador da entidade no
        Portal BASE. Como as entidades nem sempre são identificadas de forma consistente na origem,
        alguns contratos podem ficar fora desta página ou ser atribuídos a uma entidade diferente.
      </p>
    </div>
  </div>
{/if}
