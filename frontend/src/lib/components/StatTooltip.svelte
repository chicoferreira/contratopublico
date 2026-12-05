<script lang="ts">
  const {
    label,
    color,
    value,
    share,
    detail,
  }: { label: string; color?: string; value: string; share?: string; detail: string } = $props();
</script>

<div
  class="bg-popover text-muted-foreground space-y-0.5 rounded-md border px-4 py-3 text-xs tabular-nums shadow-md">
  <div class="flex items-center gap-1.5 font-medium">
    {#if color}
      <span class={["size-2 rounded-full", color]}></span>
    {/if}
    {label}
  </div>
  <div class="text-sm">
    <span class="text-popover-foreground text-lg font-semibold">{value}</span>
    {share}
  </div>
  <div>{detail}</div>
</div>
