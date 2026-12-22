use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, types::Json};

use crate::{
    ContractEntity, ContractSource, ContractType, ProcedureType, SearchableEntity,
    db::{ContractDatabase, ContractRole, column},
    eforms::{EntityActivity, EntityType},
};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entity {
    pub name: String,
    pub nif: Option<String>,
    pub location: Option<String>,
    pub entity_type: Option<EntityType>,
    pub activity: Option<EntityActivity>,
    pub sme: Option<bool>,
    pub found_names: Vec<EntityFoundName>,
    pub found_portal_ids: Vec<EntityFoundPortalId>,
    pub contracting: Option<EntityRoleStatistics>,
    pub contracted: Option<EntityRoleStatistics>,
}

/// Only what's needed to show which entity an id is.
#[derive(Debug, Serialize)]
pub struct EntityName {
    pub id: String,
    pub name: String,
    pub nif: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EntityFoundName {
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EntityFoundPortalId {
    pub id: i64,
    pub count: i64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityRoleStatistics {
    pub daily: Vec<EntityDailyStatistic>,
    pub contract_types: Vec<EntityTypeStatistic<ContractType>>,
    pub procedure_types: Vec<EntityTypeStatistic<Option<ProcedureType>>>,
    pub biggest_contracts: Vec<EntityContract>,
    pub recent_contracts: Vec<EntityContract>,
    pub counterparty_total: EntityCounterpartyTotal,
    pub biggest_counterparties: Vec<EntityCounterpartyStatistic>,
    pub frequent_counterparties: Vec<EntityCounterpartyStatistic>,
    pub amount_rank: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityContract {
    pub id: i64,
    pub object_brief_description: String,
    pub initial_contractual_price: i64,
    pub publication_date: Date,
    pub procedure_type: Option<ProcedureType>,
    pub contract_types: Vec<ContractType>,
    pub counterparties: Vec<EntityCounterparty>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EntityCounterparty {
    pub id: Option<String>,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityCounterpartyStatistic {
    pub id: String,
    pub nif: Option<String>,
    pub name: String,
    pub location: Option<String>,
    pub entity_type: Option<EntityType>,
    pub activity: Option<EntityActivity>,
    pub sme: Option<bool>,
    pub count: i64,
    pub amount: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EntityCounterpartyTotal {
    /// Number of distinct entities that this entity has been in a contract with.
    pub entities: i64,
    /// Number of contracts with those entities.
    /// A contract with two counterparties counts once for each.
    pub count: i64,
    /// Total value of those contracts, in cents.
    /// A contract with two counterparties counts once for each.
    pub amount: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EntityDailyStatistic {
    pub date: Date,
    pub count: i64,
    pub amount: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct EntityTypeStatistic<T> {
    pub r#type: T,
    pub count: i64,
    pub amount: i64,
}

impl ContractDatabase {
    /// Omits entities that no longer have contracts so the indexer can remove them.
    pub async fn get_searchable_entities(
        &self,
        ids: &[String],
    ) -> sqlx::Result<Vec<SearchableEntity>> {
        let entities = sqlx::query_file_scalar!("queries/get_searchable_entities.sql", ids)
            .fetch_all(&self.pool)
            .await?;

        // TODO: Return a struct without the labels and add them when converting it to `SearchableEntity`,
        // like `Contract` and `SearchableContract`.
        //
        // `crate::Entity` could also become `ContractParty`, so it isn't confused with `db::entity::Entity`.
        Ok(entities
            .into_iter()
            .map(|Json(entity)| SearchableEntity {
                entity_type_label: entity.entity_type.map(|t| t.label().to_string()),
                activity_label: entity.activity.map(|a| a.label().to_string()),
                ..entity
            })
            .collect())
    }

    pub async fn get_entity(&self, id: &str) -> sqlx::Result<Option<Entity>> {
        let entity = sqlx::query_file_scalar!("queries/get_entity.sql", id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(entity.map(|entity| entity.0))
    }

    /// Omits the ids that don't belong to any entity.
    pub async fn get_entity_names(&self, ids: &[String]) -> sqlx::Result<Vec<EntityName>> {
        sqlx::query_file_as!(EntityName, "queries/get_entity_names.sql", ids)
            .fetch_all(&self.pool)
            .await
    }

    pub async fn list_queued_entities(&self, limit: i64) -> sqlx::Result<Vec<String>> {
        sqlx::query_scalar!(
            "SELECT entity_id FROM entity_index_queue ORDER BY entity_id LIMIT $1",
            limit
        )
        .fetch_all(&self.pool)
        .await
    }

    pub async fn dequeue_entities(&self, ids: &[String]) -> sqlx::Result<()> {
        sqlx::query!(
            "DELETE FROM entity_index_queue WHERE entity_id = ANY($1)",
            ids
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}

pub(crate) async fn insert_contract_entities_batch(
    tx: &mut PgConnection,
    entities: &[ContractEntity],
) -> Result<(), sqlx::Error> {
    sqlx::query!(
        r#"
        INSERT INTO contract_entities (
            contract_id, role, entity_id, nif, description, portal_id,
            source, location, entity_type, activity, sme,
            publication_date, price, contract_types, procedure_type
        )
        SELECT
            e.contract_id, e.role, e.entity_id, e.nif, e.description, e.portal_id,
            e.source, e.location, e.entity_type, e.activity, e.sme,
            c.publication_date, c.initial_contractual_price, c.contract_types, c.procedure_type
        FROM UNNEST(
            $1::bigint[], $2::contract_role[], $3::text[], $4::text[], $5::text[], $6::bigint[],
            $7::contract_source[], $8::text[], $9::entity_type[], $10::entity_activity[], $11::bool[]
        ) AS e (
            contract_id, role, entity_id, nif, description, portal_id,
            source, location, entity_type, activity, sme
        )
        JOIN contracts c ON c.id = e.contract_id
        "#,
        &column(entities, |e| e.contract_id as i64),
        &column(entities, |e| e.role) as &[ContractRole],
        &column(entities, |e| e.entity.id.as_deref()) as &[Option<&str>],
        &column(entities, |e| e.entity.nif.as_deref()) as &[Option<&str>],
        &column(entities, |e| e.entity.description.as_str()) as &[&str],
        &column(entities, |e| e.portal_id.map(|id| id as i64)) as &[Option<i64>],
        &column(entities, |e| e.source) as &[ContractSource],
        &column(entities, |e| e.location.as_deref()) as &[Option<&str>],
        &column(entities, |e| e.entity_type) as &[Option<EntityType>],
        &column(entities, |e| e.activity) as &[Option<EntityActivity>],
        &column(entities, |e| e.sme) as &[Option<bool>],
    )
    .execute(&mut *tx)
    .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use sqlx::PgPool;

    use crate::{
        Contract, ContractEntity, ContractSource, ContractType, Currency, Entity, EntityStatistic,
        ProcedureType,
        db::{ContractDatabase, ContractRole},
        eforms::{EntityActivity, EntityType},
    };

    #[derive(Clone)]
    struct TestContract {
        contract: Contract,
        entities: Vec<ContractEntity>,
    }

    fn entity(role: ContractRole, id: Option<&str>) -> ContractEntity {
        ContractEntity {
            contract_id: 0,
            role,
            entity: Entity {
                id: id.map(str::to_string),
                nif: None,
                description: id.unwrap_or_default().to_string(),
            },
            portal_id: None,
            source: ContractSource::BaseApi,
            location: None,
            entity_type: None,
            activity: None,
            sme: None,
        }
    }

    fn contracting<'a>(id: impl Into<Option<&'a str>>) -> ContractEntity {
        entity(ContractRole::Contracting, id.into())
    }

    fn contracted<'a>(id: impl Into<Option<&'a str>>) -> ContractEntity {
        entity(ContractRole::Contracted, id.into())
    }

    impl ContractEntity {
        fn name(mut self, name: &str) -> Self {
            self.entity.description = name.to_string();
            self
        }

        fn portal_id(mut self, portal_id: u64) -> Self {
            self.portal_id = Some(portal_id);
            self
        }

        fn source(mut self, source: ContractSource) -> Self {
            self.source = source;
            self
        }
    }

    impl TestContract {
        fn with(mut self, mut entity: ContractEntity) -> Self {
            entity.contract_id = self.contract.id;
            self.entities.push(entity);
            self
        }
    }

    fn contract(
        id: u64,
        day: i8,
        price: isize,
        contracting: ContractEntity,
        contracted: ContractEntity,
    ) -> TestContract {
        let contract = Contract {
            id,
            publication_date: jiff::civil::date(2026, 1, day),
            initial_contractual_price: Currency(price),
            contract_types: vec![ContractType::GoodsAcquisition, ContractType::Other],
            procedure_type: (day == 1).then_some(ProcedureType::DirectAward),
            ..Contract::default()
        };

        let entities = vec![];
        TestContract { contract, entities }
            .with(contracting)
            .with(contracted)
    }

    async fn insert(
        db: &ContractDatabase,
        contracts: impl IntoIterator<Item = TestContract>,
    ) -> sqlx::Result<()> {
        let (contracts, entities): (Vec<_>, Vec<_>) = contracts
            .into_iter()
            .map(|c| (c.contract, c.entities))
            .unzip();
        db.insert_batch(&contracts, &entities.concat()).await
    }

    async fn assert_entity_statistics_match_recompute(db: &ContractDatabase) -> sqlx::Result<()> {
        let expected_by_table = [
            (
                "entity_totals",
                "SELECT entity_id, role, count(*), sum(price) FROM entities GROUP BY 1, 2",
            ),
            (
                "entity_daily",
                "SELECT entity_id, role, publication_date, count(*), sum(price) FROM entities GROUP BY 1, 2, 3",
            ),
            (
                "entity_contract_types",
                "SELECT entity_id, role, contract_type, count(*), sum(price) FROM entities, unnest(contract_types) AS contract_type GROUP BY 1, 2, 3",
            ),
            (
                "entity_procedure_types",
                "SELECT entity_id, role, procedure_type, count(*), sum(price) FROM entities GROUP BY 1, 2, 3",
            ),
            (
                "entity_names",
                "SELECT entity_id, description, count(*) FROM entities GROUP BY 1, 2",
            ),
            (
                "entity_portal_ids",
                "SELECT entity_id, portal_id, count(*) FROM entities WHERE portal_id IS NOT NULL GROUP BY 1, 2",
            ),
            (
                "entity_counterparties",
                "SELECT a.entity_id, a.role, b.entity_id, count(*), sum(a.price) FROM entities a JOIN entities b ON b.contract_id = a.contract_id AND b.role <> a.role GROUP BY 1, 2, 3",
            ),
        ];

        for (table, expected) in expected_by_table {
            let differences: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                r#"
                WITH entities AS (
                    SELECT e.contract_id, e.role, e.entity_id, e.description, e.portal_id, c.publication_date,
                        c.initial_contractual_price AS price, c.contract_types, c.procedure_type
                    FROM contract_entities e
                    JOIN contracts c ON c.id = e.contract_id
                    WHERE e.entity_id IS NOT NULL
                ),
                expected AS ({expected})
                SELECT count(*) FROM (
                    (TABLE {table} EXCEPT TABLE expected)
                    UNION ALL
                    (TABLE expected EXCEPT TABLE {table})
                ) AS differences
                "#
            )))
            .fetch_one(&db.pool)
            .await?;

            assert_eq!(differences, 0, "{table} differs from a full recompute");
        }

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn entity_statistics_match_a_full_recompute(pg_pool: PgPool) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);

        let contracts = [
            contract(1, 1, 100, contracting("A").portal_id(7), contracted("B")),
            contract(2, 1, 200, contracting("A"), contracted(None)),
            contract(3, 2, 300, contracting("B"), contracted("A")),
        ];
        insert(&db, contracts).await?;
        assert_entity_statistics_match_recompute(&db).await?;

        let rejoined = [
            contract(1, 2, 150, contracting("A").portal_id(8), contracted("C")),
            contract(2, 1, 200, contracting("B"), contracted("A")),
        ];
        insert(&db, rejoined).await?;
        assert_entity_statistics_match_recompute(&db).await?;

        db.delete_contracts(&[3]).await?;
        assert_entity_statistics_match_recompute(&db).await?;

        db.delete_all_contracts().await?;
        assert_entity_statistics_match_recompute(&db).await?;

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn searchable_entities_reflect_current_contracts(pg_pool: PgPool) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);
        let mut latest = contracted("A").name("Alpha");
        latest.location = Some("Lisboa, Portugal".into());
        latest.entity_type = Some(EntityType::La);
        latest.activity = Some(EntityActivity::Health);
        insert(
            &db,
            [
                contract(1, 1, 100, contracting("A").name("Beta"), contracted("B")),
                contract(2, 1, 200, contracting("A").name("Zulu"), contracted("C")),
                contract(3, 2, 300, contracting("A").name("Zulu"), contracted("C")),
                contract(4, 3, 0, contracting("C"), latest),
            ],
        )
        .await?;

        let ids = ["A".to_string(), "B".to_string()];
        let mut entities = db.get_searchable_entities(&ids).await?;
        entities.sort_by(|a, b| a.id.cmp(&b.id));
        let [a, b] = entities.as_slice() else {
            panic!("expected A and B")
        };
        assert_eq!(a.id, "A");
        assert_eq!(a.name, "Zulu");
        assert_eq!(a.other_names, ["Alpha", "Beta"]);
        assert_eq!(a.location.as_deref(), Some("Lisboa, Portugal"));
        assert_eq!(a.entity_type, Some(EntityType::La));
        assert_eq!(a.entity_type_label.as_deref(), Some("Autoridade local"));
        assert_eq!(a.activity, Some(EntityActivity::Health));
        assert_eq!(a.activity_label.as_deref(), Some("Saúde"));
        assert_eq!(
            a.contracting,
            Some(EntityStatistic {
                count: 3,
                amount: Currency(600)
            })
        );
        assert_eq!(
            a.contracted,
            Some(EntityStatistic {
                count: 1,
                amount: Currency(0)
            })
        );
        assert_eq!(
            a.total,
            EntityStatistic {
                count: 4,
                amount: Currency(600)
            }
        );
        assert_eq!(b.id, "B");
        assert!(b.other_names.is_empty());
        assert!(b.contracting.is_none());
        assert_eq!(
            b.contracted,
            Some(EntityStatistic {
                count: 1,
                amount: Currency(100)
            })
        );

        db.delete_contracts(&[1, 3]).await?;
        let entities = db.get_searchable_entities(&ids).await?;
        assert_eq!(entities.len(), 1);
        assert_eq!(entities[0].id, "A");
        assert_eq!(entities[0].name, "Alpha");
        assert_eq!(entities[0].other_names, ["Zulu"]);
        assert_eq!(
            entities[0].contracting,
            Some(EntityStatistic {
                count: 1,
                amount: Currency(200)
            })
        );
        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn queues_affected_entities_for_indexing(pg_pool: PgPool) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);

        let contracts = [
            contract(1, 1, 100, contracting("A"), contracted("B")),
            contract(2, 1, 200, contracting("A"), contracted(None)),
        ];
        insert(&db, contracts).await?;
        let first = db.list_queued_entities(1).await?;
        assert_eq!(first, ["A"]);
        assert_eq!(db.list_queued_entities(10).await?, ["A", "B"]);
        db.dequeue_entities(&first).await?;
        assert_eq!(db.list_queued_entities(10).await?, ["B"]);
        db.dequeue_entities(&["B".into()]).await?;

        let rejoined = contract(1, 2, 150, contracting("A"), contracted("C"));
        insert(&db, [rejoined]).await?;
        let queued = db.list_queued_entities(10).await?;
        assert_eq!(queued, ["A", "B", "C"]);
        db.dequeue_entities(&queued).await?;

        db.delete_contracts(&[1]).await?;
        assert_eq!(db.list_queued_entities(10).await?, ["A", "C"]);

        db.delete_contracts(&[2]).await?;
        db.delete_all_contracts().await?;
        assert!(db.list_queued_entities(10).await?.is_empty());

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn entity_contracts_list_the_other_role_as_counterparties(
        pg_pool: PgPool,
    ) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);
        let contracts = [contract(1, 1, 100, contracting("A"), contracted("B"))];
        insert(&db, contracts).await?;

        let entity = db.get_entity("A").await?.unwrap();
        let contracting = entity.contracting.unwrap();
        let counterparties = &contracting.recent_contracts[0].counterparties;
        assert_eq!(counterparties.len(), 1);
        assert_eq!(counterparties[0].id.as_deref(), Some("B"));
        assert!(entity.contracted.is_none());

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn entity_counterparties_are_ranked_with_their_most_common_name(
        pg_pool: PgPool,
    ) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);
        let contracts = [
            contract(1, 1, 500, contracting("A"), contracted("B")),
            contract(2, 3, 100, contracting("A"), contracted("C").name("C SA")),
            contract(3, 3, 100, contracting("A"), contracted("C").name("C SA")),
            contract(4, 2, 0, contracting("D"), contracted("C").name("C Lda")),
        ];
        insert(&db, contracts).await?;

        let contracting = db.get_entity("A").await?.unwrap().contracting.unwrap();
        let biggest = &contracting.biggest_counterparties;
        let frequent = &contracting.frequent_counterparties;

        assert_eq!(contracting.counterparty_total.entities, 2);

        assert_eq!((biggest[0].id.as_str(), biggest[0].amount), ("B", 500));
        assert_eq!((biggest[1].id.as_str(), biggest[1].amount), ("C", 200));

        assert_eq!((frequent[0].id.as_str(), frequent[0].count), ("C", 2));
        assert_eq!((frequent[1].id.as_str(), frequent[1].count), ("B", 1));

        assert_eq!(frequent[0].name, "C SA");

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn entity_counterparty_total_counts_each_counterparty(
        pg_pool: PgPool,
    ) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);
        let contracts = [
            contract(1, 1, 500, contracting("A"), contracted("B")).with(contracted("C")),
            contract(2, 2, 100, contracting("A"), contracted("C")),
            contract(3, 3, 50, contracting("A"), contracted(None)),
        ];
        insert(&db, contracts).await?;

        let contracting = db.get_entity("A").await?.unwrap().contracting.unwrap();
        let total = &contracting.counterparty_total;

        assert_eq!((total.entities, total.count, total.amount), (2, 3, 1100));

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn entities_are_ranked_by_amount_within_each_role(pg_pool: PgPool) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);
        let contracts = [
            contract(1, 1, 300, contracting("A"), contracted("B")),
            contract(2, 1, 300, contracting("A"), contracted("C")),
            contract(3, 1, 200, contracting("A"), contracted("D")),
        ];
        insert(&db, contracts).await?;

        for (id, rank) in [("B", 1), ("C", 1), ("D", 3)] {
            let contracted = db.get_entity(id).await?.unwrap().contracted.unwrap();
            assert_eq!(contracted.amount_rank, Some(rank), "{id}");
        }

        let contracting = db.get_entity("A").await?.unwrap().contracting.unwrap();
        assert_eq!(contracting.amount_rank, Some(1));

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn entity_details_come_from_the_most_recent_api_contract(
        pg_pool: PgPool,
    ) -> sqlx::Result<()> {
        let db = ContractDatabase::new(pg_pool);

        let portal = || contracting("A").source(ContractSource::BasePortal);

        let older = contract(1, 1, 0, contracting("A"), contracted(None));
        let newer = contract(2, 2, 0, contracting("A"), contracted(None));
        let newest = contract(3, 3, 0, portal(), contracted(None));
        let source_contract = async || {
            sqlx::query_scalar::<_, i64>("SELECT contract_id FROM entity_details")
                .fetch_optional(&db.pool)
                .await
        };

        insert(&db, [newer.clone(), older.clone()]).await?;
        assert_eq!(source_contract().await?, Some(2));

        insert(&db, [older]).await?;
        assert_eq!(source_contract().await?, Some(2));

        insert(&db, [newest]).await?;
        assert_eq!(source_contract().await?, Some(2));

        insert(&db, [contract(2, 2, 0, portal(), contracted(None))]).await?;
        assert_eq!(source_contract().await?, Some(1));

        db.delete_contracts(&[1]).await?;
        assert_eq!(source_contract().await?, Some(3));

        db.delete_all_contracts().await?;
        assert_eq!(source_contract().await?, None);

        Ok(())
    }
}
