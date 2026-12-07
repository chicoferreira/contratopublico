import { error } from "@sveltejs/kit";
import type { PageLoad } from "./$types";
import { getEntity } from "$lib";

export const load: PageLoad = async ({ params, fetch }) => {
  const result = await getEntity(params.id, fetch);

  if (!result.ok) {
    const rateLimited = result.status === 429;
    return {
      entity: null,
      rateLimited,
      error: rateLimited ? null : result.message,
    };
  }

  if (!result.data) {
    error(404, "Entidade não encontrada");
  }

  return { entity: result.data, rateLimited: false, error: null };
};
