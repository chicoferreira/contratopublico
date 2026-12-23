# Entities

This document explains how the entity pages and the entity search work. It covers how we group the entities of different contracts into one page, how we compute the page's statistics without it being slow, and how we keep the search index up to date.

Every entity has its own page, at `/entity/<id>`, with a summary of some statistics from its contracts. The page shows how many contracts the entity made and how much they were worth, over time and by contract type and procedure type. It also lists the entities it made contracts with, and its biggest and most recent contracts. Besides the statistics, it shows some of the entity's information, like its name, country, region, type and activity.

An entity can be contracting on some contracts and contracted on others (`role` in the rest of the document). The page shows the statistics of each separately.

## Grouping

To give each entity one page, we need to know which entities on different contracts are the same one. There's no id that identifies an entity on every contract in a stable manner, so we give each one our own, and entities with the same id share the same page.

The NIF is the natural choice, but it isn't always enough. The same NIF can be present in different contracts in more than one way, like `PT500100100` and `500100100`. Some entities don't have one shown at all, for example, individuals have their NIF hidden because of GDPR. For these, we can use the entity id from Portal BASE, which groups entities on its own (presumably with access to the hidden NIF), but only on contracts we have from Portal BASE, as the BASE API doesn't have this id available.

Grouping by the name doesn't work either. An entity's name isn't consistent between contracts, since each contract can write it with a different casing or spelling, and many people share the same name, so merging them automatically would be hard, if not impossible.

With all this in mind, the id is chosen in this order:

1. If it has a NIF, the id is the NIF in uppercase, keeping only its letters, digits and dashes. Portuguese, Spanish and Dutch NIFs are also written in a single way, so `PT500100100` becomes `500100100`, `ES-B98938541` becomes `B98938541` and `814614723B01` becomes `NL814614723B01`. Other NIFs are left as they are, since without their dashes or prefix they could be mistaken for a Portuguese one.
2. If it has no NIF, but the contract comes from [Portal BASE](ARCHITECTURE.md#data-sources), the id is `p-` followed by the entity's Portal BASE id, so no conflict arises with NIFs.
3. Otherwise, it gets no id and no page, since we can't group it reliably. Its contracts show its name without a link instead.

## Statistics

Now that we have a stable way to identify each entity, we can compute the statistics for its page. Computing the page's numbers on every visit would mean going through all the entity's contracts, which gets very slow very fast. So we compute them ahead of time, and keep them in these tables:

| Table                    | Used for                     | Grouped by                                    | Holds             |
| ------------------------ | ---------------------------- | --------------------------------------------- | ----------------- |
| `entity_totals`          | all contracts per role       | `entity_id`, `role`                           | `count`, `amount` |
| `entity_daily`           | contracts made per day       | `entity_id`, `role`, `publication_date`       | `count`, `amount` |
| `entity_contract_types`  | contracts per contract type  | `entity_id`, `role`, each of `contract_types` | `count`, `amount` |
| `entity_procedure_types` | contracts per procedure type | `entity_id`, `role`, `procedure_type`         | `count`, `amount` |
| `entity_counterparties`  | who it made contracts with   | `entity_id`, `role`, `counterparty_id`        | `count`, `amount` |
| `entity_names`           | the most common names        | `entity_id`, `description`                    | `count`           |
| `entity_portal_ids`      | its pages on Portal BASE     | `entity_id`, `portal_id`                      | `count`           |

`entity_totals` has the entity's totals in each role. The page also uses it to rank the entity by amount, by counting how many entities have a higher one. The lower the rank, the longer the count takes, so only the top 1000 of each role are ranked, and the page shows the biggest contract for the rest.

`entity_daily` has one row for each day the entity made contracts, with how many it made that day and their total value. The frontend then groups them in months and years.

`entity_contract_types` and `entity_procedure_types` do the same per contract type and per procedure type.

`entity_counterparties` does the same for each entity on the other side of its contracts (the contracted entities when it's contracting, and the other way around), so the page can list who the entity made contracts with, and how many and how much with each.

`entity_names` counts how many contracts use each name of the entity, so the page can show the most common one. `entity_portal_ids` does the same for its Portal BASE ids, so the page can link to them.

The first five tables have separate rows for each role, so the page can show the statistics of each role separately.

Besides these, `entity_details` also keeps the facts about each entity, like its country, region and activity.

All these tables have indexes made for the queries the page runs, to keep them fast (see the [migration](../backend/migrations/20261102120001_create_contract_tables.sql)).

## Keeping the statistics up to date

Contracts are added, changed and removed all the time, and the statistics have to follow. Computing every table again after each change would take too long, so we only update the numbers that change. When a contract is added, its count and value are added to the statistics of each of its entities, and when it's removed, they're subtracted. Because of this, we never have to build the tables from scratch.

A trigger on `contract_entities`, the table where the [join](ARCHITECTURE.md#join) saves the entities of each contract, does this and also keeps `entity_details` up to date.

Besides the entity's id and role, the statistics need the contract's date, price and types, so each row in `contract_entities` keeps a copy of them, so the trigger never has to join with the `contracts` table.

```mermaid
flowchart LR
    Joiner --> ContractEntities[(contract_entities)]
    ContractEntities -->|trigger| Statistics[(Statistics)]
```

## Search

Entities can also be searched at `/entity`, by name, NIF or any other name they appear with. This uses the Meilisearch `entities` index (see [Search indexing](ARCHITECTURE.md#search-indexing)), where each entity's document has its names, details and contract totals, built from the [statistics tables](#statistics).

The entity filters of the contract search suggest entities from the same index. When the page loads with entities already selected, it gets their names from `/api/entity/names`, as the URL only has their ids.

A document adds up every contract of the entity, so it can't be built from a single contract the way a contract's document is. It has to be built from the statistics after they're updated, and when a contract changes, the documents of all its entities have to be updated.

So the trigger that updates the statistics also adds the id of every entity it touches to a `entity_index_queue` table.

The joiner then empties the queue in batches. For each batch of ids, it builds the documents with [one query](../backend/crates/common/queries/get_searchable_entities.sql) and saves them to Meilisearch.

```mermaid
sequenceDiagram
    participant Joiner
    participant Postgres
    participant Meilisearch
    Joiner->>Postgres: Save the contracts
    Note over Postgres: Triggers update the statistics<br/>and queue the affected entities
    Joiner->>Postgres: Read the queued entities' statistics
    Joiner->>Meilisearch: Save the entity documents
    Joiner->>Postgres: Remove the entities from the queue
```

If the joiner stops halfway, the ids are still in the queue, and the next run picks them up.

A `rejoin` clears the joined contracts, the statistics, the queue and both search indexes. The contracts are then joined again in batches, and the entities of each batch are added back to the index as it's saved.
