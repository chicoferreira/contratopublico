import { error } from "@sveltejs/kit";
import type { PageLoad } from "./$types";
import { getContract } from "$lib";

export const load: PageLoad = async ({ params, fetch }) => {
  const contractId = Number(params.id);

  if (!Number.isSafeInteger(contractId) || contractId < 0) {
    error(404, "Contrato não encontrado");
  }

  const result = await getContract(contractId, fetch);

  if (!result.ok) error(result.status || 503, result.message);

  if (!result.data) {
    error(404, "Contrato não encontrado");
  }

  return { contract: result.data };
};
