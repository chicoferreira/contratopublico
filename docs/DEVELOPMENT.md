# Development

How to run [contratopublico.pt](https://contratopublico.pt/) locally. Read [Architecture](ARCHITECTURE.md) first for how the system fits together.

## Project layout

- [`backend/crates/api/`](../backend/crates/api/) has the backend API
- [`backend/crates/common/`](../backend/crates/common/) has the shared types and functions
- [`backend/crates/scraper/`](../backend/crates/scraper/) has the scrapers, the join and the `cli` binary
- [`backend/migrations/`](../backend/migrations/) has the Postgres migrations
- [`frontend/`](../frontend/) has the SvelteKit frontend
- [`deploy/`](../deploy/) has the deployment files
- [`docs/`](../docs/) has the project documentation

## Running locally

You need [Docker](https://www.docker.com/), [Rust](https://www.rust-lang.org/tools/install) and [Bun](https://bun.sh/).

### Postgres and Meilisearch

Copy `deploy/.env.example` to `deploy/.env`, then:

```
docker compose -f deploy/compose.dev.yml up -d
```

### Backend

```
cd backend
cargo run --release --bin backend                   # API
cargo run --release --bin backend -- --no-scraper   # API with scraping disabled
cargo run --release --bin backend -- --help         # Show every option
```

The backend serves the API on port 3000.

`sqlx` checks the queries at compile time against the database in `DATABASE_URL`, which the tests also use. To set it up, with [sqlx-cli](https://crates.io/crates/sqlx-cli) installed:

```
cd backend
cp .env.example .env     # has DATABASE_URL
cargo sqlx migrate run   # creates the tables
```

Without `DATABASE_URL`, sqlx uses the query data saved in `backend/.sqlx` instead.

### Frontend

```
cd frontend
bun install
bun run dev
```

Vite prints the site's address. In dev mode, [`/api` requests](../frontend/src/routes/api/[...path]/+server.ts) go to the backend at `http://localhost:3000`, or to the one in `BACKEND_URL` if set.

### Getting contracts

The database starts empty. The backend scrapes Portal BASE by default, which needs no setup, but its rate limit makes filling the database take months. Once you have enough contracts, you can start it with `--no-scraper` to stop scraping and avoid hitting the rate limit. If you only need some data to test with, you can ask an agent to generate a few PoC contracts instead.

The fastest way to get every contract is the BASE API, which downloads them all in about 8 minutes but needs a token. To get a token, you can open a ticket on the [IMPIC helpdesk](https://www.impic.pt/support/open.php) with the topic "Contratos Publicos / Pedido de acesso a API Portal Base". IMPIC sends the token once they approve the request, which can take a few days.

Once you have it, set `BASE_API_TOKEN` and download every contract with:

```
cargo run --release --bin cli sync-base-api
```

While `BASE_API_TOKEN` is set, the backend keeps them up to date, unless it runs with `--no-scraper`.

As a last resort, if you are only changing the frontend, you can point it at production by setting `BACKEND_URL` to `https://contratopublico.pt` (although not recommended because you might get rate limited).

## CLI

From `backend/`, run with `cargo run --release --bin cli <command>`:

- `sync-base-api` downloads every contract from the BASE API
- `rejoin` deletes the joined contracts and clears the contract and entity search indexes, then queues every contract to be joined again
- `fetch <id>` prints a contract from Portal BASE without saving it
- `fetch-page <page>` prints a page of the Portal BASE contract list without saving it

## Checks

From `backend/`:

```
cargo fmt
cargo clippy --workspace --all-targets -- -D warnings
cargo test
```

The `sqlx` tests need a database, see [Postgres and Meilisearch](#postgres-and-meilisearch) and [Backend](#backend) on how to set it up.

The Docker build has no database, so it uses the query data saved in `backend/.sqlx`. After changing a query, make sure to update it with `cargo sqlx prepare --workspace`.

From `frontend/`:

```
bun fmt <changed files>
bun run check
bun run build
```
