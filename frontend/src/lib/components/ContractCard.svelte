<script lang="ts">
  import { type EntityRole, type SearchableContract, type SearchedContract } from "$lib/types/api";
  import { Building, CalendarDays, Signature, FileText } from "@lucide/svelte";
  import ContractCardInfoRow from "./ContractCardInfoRow.svelte";
  import Highlighted from "./Highlighted.svelte";
  import Card from "./Card.svelte";
  import SearchCardTitle from "./SearchCardTitle.svelte";
  import ContractProcedureTypeBadge from "./ContractProcedureTypeBadge.svelte";
  import ContractTypeBadge from "./ContractTypeBadge.svelte";
  import ContractPrice from "./ContractPrice.svelte";
  import ContractCpvBadge from "./ContractCpvBadge.svelte";
  import ContractPlaceBadge from "./ContractPlaceBadge.svelte";
  import EntityName from "./EntityName.svelte";
  import NifPopover from "./NifPopover.svelte";
  import { itemRanges } from "$lib/highlight";
  import { getBaseGovContractUrl } from "$lib";
  import { formatDate } from "$lib/utils";

  let { contract }: { contract: SearchedContract } = $props();

  function renderHighlightedField(field: keyof SearchableContract) {
    return {
      content: contract[field]?.toString(),
      ranges: contract.matchingRanges[field],
    };
  }
</script>

{#snippet entities(role: EntityRole)}
  {#each contract[role] as entity, index (index)}
    {@const ranges = itemRanges(contract.matchingRanges, index)}
    <div>
      <EntityName
        id={entity.id}
        name={entity.description}
        nameRanges={ranges[`${role}.description`]} />
      <NifPopover nif={entity.nif} class="text-muted-foreground text-sm">
        ({#if entity.nif}<Highlighted
            content={entity.nif}
            ranges={ranges[`${role}.nif`]} />{:else}Sem NIF{/if})
      </NifPopover>
    </div>
  {:else}
    <span class="text-muted-foreground">Não informado</span>
  {/each}
{/snippet}

<Card class="space-y-3">
  <div class="flex flex-col gap-2 md:flex-row md:items-start md:justify-between">
    <div class="space-y-1">
      <SearchCardTitle
        href={"/contract/" + contract.id}
        label={`Ver detalhes do contrato #${contract.id}`}>
        <Highlighted {...renderHighlightedField("objectBriefDescription")} />
      </SearchCardTitle>
      <div class="flex flex-wrap items-start gap-x-2 gap-y-1">
        {#if contract.procedureType}
          <ContractProcedureTypeBadge
            type={contract.procedureType}
            titleRanges={contract.matchingRanges["procedureTypeTitle"]}
            subtitleRanges={contract.matchingRanges["procedureTypeSubtitle"]} />
        {/if}

        {#each contract.contractTypes as type, index (type)}
          <ContractTypeBadge
            {type}
            mixed={contract.contractTypes.length > 1}
            ranges={itemRanges(contract.matchingRanges, index)["contractTypeLabels"]} />
        {/each}

        {#each contract.executionPlaces as place, index (index)}
          <ContractPlaceBadge
            {place}
            total={contract.executionPlaces.length}
            ranges={itemRanges(contract.matchingRanges, index)} />
        {/each}

        {#each contract.cpvs as cpv, index (index)}
          <ContractCpvBadge
            {cpv}
            main={cpv.main}
            value={contract.cpvs.length > 1 ? cpv.value : null}
            ranges={itemRanges(contract.matchingRanges, index)} />
        {/each}
      </div>
    </div>
    <ContractPrice
      initialContractualPrice={contract.initialContractualPrice}
      baseGovUrl={getBaseGovContractUrl(contract.id)} />
  </div>

  <div class="grid gap-x-8 gap-y-3 md:grid-flow-col md:grid-cols-2 md:grid-rows-[auto_auto]">
    <ContractCardInfoRow
      Icon={FileText}
      label={contract.contracting.length === 1 ? "Contratante" : "Contratantes"}>
      {#snippet popoverContent()}
        <p>Entidade pública responsável pela contratação e registo do contrato.</p>
        <p>
          Também conhecida como
          <span class="text-primary font-semibold"> Entidade adjudicante </span>.
        </p>
      {/snippet}
      {#snippet value()}
        {@render entities("contracting")}
      {/snippet}
    </ContractCardInfoRow>
    <ContractCardInfoRow
      Icon={Building}
      label={contract.contracted.length === 1 ? "Contratado" : "Contratados"}>
      {#snippet popoverContent()}
        <p>Entidade selecionada para a prestação de serviços.</p>
        <p>
          Também conhecida como
          <span class="text-primary font-semibold"> Entidade adjudicatária </span>.
        </p>
      {/snippet}
      {#snippet value()}
        {@render entities("contracted")}
      {/snippet}
    </ContractCardInfoRow>
    <ContractCardInfoRow Icon={CalendarDays} label="Data de Publicação">
      {#snippet popoverContent()}
        <p>Data de publicação do contrato na plataforma BASE.</p>
      {/snippet}
      {#snippet value()}
        {contract.publicationDate != null ? formatDate(contract.publicationDate) : "Não informado"}
      {/snippet}
    </ContractCardInfoRow>
    <ContractCardInfoRow Icon={Signature} label="Data do Contrato">
      {#snippet popoverContent()}
        <p>Data de assinatura e formalização do contrato.</p>
      {/snippet}
      {#snippet value()}
        {contract.signingDate != null ? formatDate(contract.signingDate) : "Não informado"}
      {/snippet}
    </ContractCardInfoRow>
  </div>
</Card>
