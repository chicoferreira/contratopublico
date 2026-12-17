<script lang="ts">
  import { Separator } from "$lib/components/ui/separator";
  import Card from "$lib/components/Card.svelte";

  const { icon: CardIcon, title, children } = $props();
</script>

<Card class="space-y-3">
  <div class="text-muted-foreground flex items-center gap-2 text-sm font-semibold uppercase">
    <CardIcon class="h-4 w-4" />
    {title}
  </div>
  <Separator />
  {@render children()}
</Card>
