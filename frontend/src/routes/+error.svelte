<script lang="ts">
  import { page } from "$app/state";
  import { Building, FileQuestion, FileText } from "@lucide/svelte";
  import ErrorDisplay from "$lib/components/ErrorDisplay.svelte";
  import HeadMeta from "$lib/components/HeadMeta.svelte";
  import SlowDown from "$lib/components/SlowDown.svelte";
  import * as Empty from "$lib/components/ui/empty";
  import { DEFAULT_DESCRIPTION, SITE_NAME } from "$lib/meta";

  const notFound = $derived.by(() => {
    switch (page.route.id) {
      case "/contract/[id]":
        return {
          icon: FileText,
          title: "Contrato não encontrado",
          subject: "nenhum contrato",
          reason: "o contrato ter sido removido do Portal BASE",
        };
      case "/entity/[id]":
        return {
          icon: Building,
          title: "Entidade não encontrada",
          subject: "nenhuma entidade",
          reason: "a entidade ainda não ter contratos publicados",
        };
      default:
        return { icon: FileQuestion, title: "Página não encontrada", subject: null, reason: null };
    }
  });

  const title = $derived.by(() => {
    switch (page.status) {
      case 404:
        return "Não encontrado";
      case 429:
        return "Demasiados pedidos";
      default:
        return "Erro";
    }
  });
</script>

<HeadMeta title="{SITE_NAME} - {title}" description={DEFAULT_DESCRIPTION} />

{#if page.status === 404}
  <Empty.Root class="min-h-[60vh]">
    <Empty.Header>
      <Empty.Media variant="icon" class="size-10">
        <notFound.icon class="size-5" />
      </Empty.Media>
      <Empty.Title class="text-lg" role="heading" aria-level={1}>{notFound.title}</Empty.Title>
      <Empty.Description>
        {#if notFound.subject}
          Não existe {notFound.subject} com o identificador
          <code class="bg-muted text-foreground rounded px-1.5 py-0.5 font-mono text-xs"
            >{page.params.id}</code
          >. O link pode estar errado ou {notFound.reason}.
        {:else}
          O endereço que procuras não existe.
        {/if}
      </Empty.Description>
    </Empty.Header>
  </Empty.Root>
{:else if page.status === 429}
  <SlowDown />
{:else}
  <ErrorDisplay status={page.status} message={page.error?.message ?? "Erro desconhecido"} />
{/if}
