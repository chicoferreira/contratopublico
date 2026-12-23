<script lang="ts">
  import { Badge } from "$lib/components/ui/badge/index.js";
  import { cn } from "$lib/utils.js";

  let { class: className }: { class?: string } = $props();
</script>

<Badge class={cn("bg-blue-600 text-white", className)}>Novo</Badge>
