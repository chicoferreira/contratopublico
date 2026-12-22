import { dev } from "$app/environment";
import { env } from "$env/dynamic/private";
import { error } from "@sveltejs/kit";
import type { RequestHandler } from "./$types";

const BACKEND_URL = env.BACKEND_URL || "http://localhost:3000";

// Catch-all API proxy for all routes starting with /api
// Only used in SSR and development.
// In SSR the svelte fetch function will run this function automatically without doing any network calls.
// In production and client-side we use rpxy and will redirect /api client fetch requests to the backend

async function proxyRequest(method: string, url: URL, request: Request, isSubRequest: boolean) {
  if (!dev && !isSubRequest) {
    error(404, "Not Found");
  }

  const headers = new Headers(request.headers);
  headers.set("accept-encoding", "identity");

  const options: RequestInit = { method, headers };

  if (method !== "GET" && method !== "HEAD") {
    options.body = await request.text();
  }

  return await fetch(`${BACKEND_URL}${url.pathname}${url.search}`, options);
}

export const GET: RequestHandler = async ({ url, request, isSubRequest }) => {
  return await proxyRequest("GET", url, request, isSubRequest);
};

export const POST: RequestHandler = async ({ url, request, isSubRequest }) => {
  return await proxyRequest("POST", url, request, isSubRequest);
};
