<script>
  import Link from "./Link.svelte";

  const currentYear = new Date().getFullYear();
</script>

<footer class="bg-muted/30 border-y">
  <div class="text-muted-foreground container mx-auto space-y-5 px-4 py-7 text-center text-sm">
    <div class="mx-auto max-w-2xl space-y-2">
      <p>
        Site não afiliado ao
        <span class="text-primary font-semibold">IMPIC</span>
        nem ao
        <span class="text-primary font-semibold">Governo de Portugal</span>
      </p>
      <p>
        Todas as informações são públicas e recolhidas do
        <Link url="https://www.base.gov.pt" class="!text-primary hover:!text-primary font-medium">
          Portal BASE
        </Link>
      </p>
    </div>

    <p>
      Desenvolvido por
      <Link
        url="https://github.com/chicoferreira"
        class="!text-primary hover:!text-primary !font-medium"
        showIcon={false}>
        chicoferreira
      </Link> © {currentYear}
    </p>
  </div>
</footer>
