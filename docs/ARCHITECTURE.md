# Architecture

How the system fits together: where the data lives and how it gets from its sources to the site. See [Concepts](CONCEPTS.md) for what the terms mean.

## Overview

```mermaid
flowchart LR
    Portal[Portal BASE] --> Scrapers
    BaseApi[BASE API] --> Scrapers
    Scrapers --> Postgres[(Postgres)]
    Postgres <--> Joiner
    Joiner --> Meilisearch[(Meilisearch)]
    Postgres --> API
    Meilisearch --> API
    API --> Frontend
```

The scrapers [fetch](#fetch) the contracts from both sources, the joiner [joins](#join) them and [indexes](#search-indexing) them for search, and the API [serves](#serving) them to the frontend.

## Data layers

The data goes through three layers, each built from the one before:

| Layer  | Where                                                                            | Written by              |
| ------ | -------------------------------------------------------------------------------- | ----------------------- |
| Raw    | `raw_contracts`                                                                  | Scrapers                |
| Joined | `contracts`, `contract_entities` and the [entity tables](ENTITIES.md#statistics) | Joiner and its triggers |
| Search | Meilisearch `contracts` and `entities` indexes                                   | Joiner                  |

The raw data is the source of truth coming from the [data sources](#data-sources). The other layers are computed from it, so they can always be rebuilt with a `rejoin`.

## Data sources

The data comes from two sources, the [BASE API](https://www.base.gov.pt/APIBase2V2) and the [Portal BASE website](https://www.base.gov.pt/). Both have contracts, entities and modifications, but each has fields the other doesn't and they differ a lot in how fast they can be read, so we need both.

The BASE API requires an access token (see [how to get one](DEVELOPMENT.md#getting-contracts)). A full download takes about 8 minutes, so we can use it to refresh the whole database quickly. It can also return only the contracts whose last update was in the last few days.

The Portal BASE website is public, and we scrape the API that feeds the frontend. Unlike the BASE API, which only goes back to 2012, it has every contract. It's also more up to date, since the BASE API is only updated twice a day, and it's the only source of documents, the income flag and entity ids. However, its rate limit is very restrictive.

[dados.gov](https://dados.gov.pt/) also has this data, but it's the same data as the BASE API and is only published weekly, so we don't use it.

## Pipeline

### Fetch

The fetch step downloads the contracts from both sources and saves them as received in the `raw_contracts` table, with one row per contract and source. The join step processes them later.

```sql
CREATE TYPE contract_source AS ENUM ('base_portal', 'base_api');

CREATE TABLE raw_contracts (
    source contract_source NOT NULL,
    contract_id BIGINT NOT NULL,
    data JSONB NOT NULL,
    fetched_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    PRIMARY KEY (source, contract_id)
);
```

This lets us run the join step again whenever we want to handle existing fields differently.

The Portal BASE is scraped as new contracts appear, respecting the rate limit. The scraper goes through each page of contracts, checks whether any haven't been scraped yet, and downloads each of those.

The BASE API is checked every hour. We download the contracts whose last update was in the last 2 days, adding the new ones and updating the ones we already have.

The hourly check can miss changes, and it never sees the contracts that were removed from the API. So every week, every contract is downloaded again. This is done into a temporary table and compared with the saved ones, so we can tell which contracts were added, changed or deleted, and only those are applied to `raw_contracts`. This download can also be run manually with the CLI (e.g., when first setting up the database).

When a contract is deleted from the BASE API, it's fetched again from the Portal BASE source, to check whether the portal still has it. If it doesn't, its portal row is deleted too. It's then queued for the [join](#join), which removes it from Postgres and Meilisearch if neither source has it.

When a contract in the BASE API changes, we could also fetch it again from the Portal BASE, but we don't, to keep the requests to the portal at a minimum.

The contracts to fetch again are kept in a `portal_refetch_queue` table. The scraper then fetches every contract in the queue, and removes each one once it's saved.

```sql
CREATE TABLE portal_refetch_queue (
    contract_id BIGINT PRIMARY KEY
);

CREATE TRIGGER base_api_contracts_deleted AFTER DELETE ON raw_contracts
REFERENCING OLD TABLE AS changed FOR EACH STATEMENT EXECUTE FUNCTION enqueue_portal_refetch();
```

### Join

The join merges the data from both sources into one coherent contract, with every field parsed and in a consistent format. The result is saved to the `contracts` table in Postgres and to Meilisearch, which is what the site uses.

The contracts to join are kept in a `join_queue` table, which works like the [portal refetch queue](#fetch). A trigger on `raw_contracts` adds a contract to it every time one of its rows is added, changes or is deleted, and notifies the joiner with `pg_notify`. The joiner then goes through the queue: for each contract, it reads its rows from `raw_contracts`, joins them, saves the result to `contracts` and Meilisearch, and removes the contract from the queue.

If the contract has no rows left, it's deleted from `contracts` and Meilisearch instead, so the site only shows contracts that are still in one of the sources.

```sql
CREATE TABLE join_queue (
    contract_id BIGINT PRIMARY KEY,
    version BIGINT NOT NULL DEFAULT 0
);

CREATE TRIGGER raw_contracts_inserted AFTER INSERT ON raw_contracts
REFERENCING NEW TABLE AS changed FOR EACH STATEMENT EXECUTE FUNCTION enqueue_join();

CREATE TRIGGER raw_contracts_updated AFTER UPDATE ON raw_contracts
REFERENCING NEW TABLE AS changed FOR EACH STATEMENT EXECUTE FUNCTION enqueue_join();

CREATE TRIGGER raw_contracts_deleted AFTER DELETE ON raw_contracts
REFERENCING OLD TABLE AS changed FOR EACH STATEMENT EXECUTE FUNCTION enqueue_join();
```

If a contract changes again while it's being joined, its version goes up, so it stays in the queue and is joined again on the next run.

The join also groups the entities and computes their statistics for the `/entity/<id>` pages, see [Entities](ENTITIES.md).

### Search indexing

Search runs on Meilisearch, which has two indexes, `contracts` and `entities`. Their documents are copies of the Postgres data optimized for search and for the information shown in the result cards (`SearchableContract` and `SearchableEntity` in [`common`](../backend/crates/common/src/lib.rs)). The individual pages themselves are read from Postgres directly.

The joiner keeps both indexes in sync with Postgres, but in different ways:

- **Contracts** are indexed as they're joined. Each contract is saved to Meilisearch right after it's saved to Postgres, and deleted from both when neither source has it anymore.
- **Entities** are indexed after the join. An entity's document has the totals of all its contracts, so it can't be built from the contract being joined. Instead, when a contract changes, its entities are added to a queue. Once the contracts are saved, the joiner rebuilds the document of each entity in the queue from its [statistics](ENTITIES.md#statistics) in Postgres (see [Entities](ENTITIES.md#search)).

### Serving

The API is an [axum](https://github.com/tokio-rs/axum) server, with its routes in [`router.rs`](../backend/crates/api/src/router.rs):

| Endpoint                              | Reads from                                        |
| ------------------------------------- | ------------------------------------------------- |
| `POST /api/contract/search`           | Meilisearch `contracts` index                     |
| `POST /api/entity/search`             | Meilisearch `entities` index                      |
| `GET /api/contract/{id}`              | Postgres `contracts`                              |
| `GET /api/entity/{id}`                | Postgres [entity tables](ENTITIES.md#statistics)  |
| `GET /api/entity/names`               | Postgres [entity tables](ENTITIES.md#statistics)  |
| `GET /api/statistics`                 | Memory, recomputed every 15 minutes from Postgres |
| `GET /api/cpvs`, `GET /api/locations` | Static data built into the binary                 |
