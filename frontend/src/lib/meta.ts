export const SITE_NAME = "Contrato Público";
export const DEFAULT_DESCRIPTION =
  "Motor de pesquisa de contratos públicos. Encontra rapidamente contratos do setor público português.";

function truncate(value: string, maxLength: number) {
  if (value.length <= maxLength) return value;
  return `${value.slice(0, maxLength - 1)}…`;
}

export function searchMeta(query: string, page: { title: string; description: string }) {
  const normalizedQuery = query.trim();
  if (!normalizedQuery) return page;
  return {
    title: `${page.title} - ${truncate(normalizedQuery, 80)}`,
    description: `Resultados para "${truncate(normalizedQuery, 60)}" no ${SITE_NAME}.`,
  };
}
