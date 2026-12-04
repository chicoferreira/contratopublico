<script lang="ts">
  import * as Tabs from "$lib/components/ui/tabs/index.js";

  let { value = $bindable() }: { value: "amount" | "count" } = $props();
</script>

<Tabs.Root bind:value>
  <Tabs.List>
    <Tabs.Trigger value="amount">Valor</Tabs.Trigger>
    <Tabs.Trigger value="count">Contratos</Tabs.Trigger>
  </Tabs.List>
</Tabs.Root>
