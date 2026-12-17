# AGENTS.md

[contratopublico.pt](https://contratopublico.pt/) is a search service for Portuguese public contracts. Read the doc that covers your task:

- [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for the project layout, running locally, the CLI and the checks
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for the data sources and the fetch, join and serve pipeline
- [docs/CONCEPTS.md](docs/CONCEPTS.md) for the public procurement terms
- [docs/ENTITIES.md](docs/ENTITIES.md) for entity grouping, statistics and search

If `.local/AGENTS.local.md` exists, read it.

## Rules

- Keep [`frontend/src/lib/types/api.ts`](frontend/src/lib/types/api.ts) in sync with the backend API types.
- Update the [privacy policy](frontend/src/routes/privacy/+page.svelte) when changing user data collection or logging.
- Add notable user-facing changes to the [changelog](frontend/src/lib/changelog.ts) in a separate commit that references the PR that implements them (or the commit, when there's no PR) and the issue they solve, if any.
- Write code, identifiers and commit messages in English, and site text in Portuguese (pt-PT).
- Only comment what the code can't say on its own, like why something is done a certain way, a workaround or an invariant that must hold. Don't comment what the code does.
- Write short imperative commit messages without a prefix.
- Run the [checks](docs/DEVELOPMENT.md#checks) before finishing.
