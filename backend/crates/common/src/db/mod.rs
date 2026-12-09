use anyhow::Context;
use jiff_sqlx::{Date, ToSqlx};
use sqlx::{PgConnection, PgPool, types::Json};

use crate::{Contract, ContractEntity, ContractType, ProcedureType};

use entity::insert_contract_entities_batch;

pub mod entity;
pub mod statistics;

#[derive(Debug, Clone, Copy, PartialEq, sqlx::Type)]
#[sqlx(type_name = "contract_role", rename_all = "snake_case")]
pub enum ContractRole {
    Contracting,
    Contracted,
}

#[derive(Debug, Clone)]
pub struct ContractDatabase {
    pub(crate) pool: PgPool,
}

#[derive(clap::Parser)]
pub struct PostgresConfig {
    #[clap(long, env = "POSTGRES_HOST", default_value = "localhost")]
    pub postgres_host: String,
    #[clap(long, env = "POSTGRES_PORT", default_value = "5432")]
    pub postgres_port: u16,
    #[clap(long, env = "POSTGRES_USER", default_value = "contratopublico")]
    pub postgres_user: String,
    #[clap(long, env = "POSTGRES_PASSWORD", default_value = "contratopublico")]
    pub postgres_password: String,
    #[clap(long, env = "POSTGRES_DB", default_value = "contratopublico")]
    pub postgres_db: String,
}

impl PostgresConfig {
    pub async fn connect(&self) -> anyhow::Result<PgPool> {
        let options = sqlx::postgres::PgConnectOptions::new()
            .host(&self.postgres_host)
            .port(self.postgres_port)
            .username(&self.postgres_user)
            .password(&self.postgres_password)
            .database(&self.postgres_db);

        let pg_pool = PgPool::connect_with(options)
            .await
            .context("Failed to connect to database")?;

        sqlx::migrate!("../../migrations")
            .run(&pg_pool)
            .await
            .context("Failed to run migrations")?;

        Ok(pg_pool)
    }
}

impl ContractDatabase {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_contract(&self, id: u64) -> Result<Option<Contract>, sqlx::Error> {
        let contract = sqlx::query_file_scalar!("queries/get_contract.sql", id as i64)
            .fetch_optional(&self.pool)
            .await?;

        Ok(contract.map(|contract| contract.0))
    }

    pub async fn delete_contracts(&self, ids: &[i64]) -> Result<(), sqlx::Error> {
        // ON DELETE CASCADE also deletes every row of these contracts in the relationship tables
        sqlx::query("DELETE FROM contracts WHERE id = ANY($1)")
            .bind(ids)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Deletes every contract, along with the entities.
    pub async fn delete_all_contracts(&self) -> Result<(), sqlx::Error> {
        sqlx::query("TRUNCATE contracts CASCADE")
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    pub async fn insert_batch(
        &self,
        contracts: &[Contract],
        entities: &[ContractEntity],
    ) -> Result<(), sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        // Delete the old version of contracts already joined, so their relationships are replaced
        // This is done in one batch so the entity statistics trigger runs only once
        delete_contracts_batch(&mut tx, contracts).await?;

        // TODO: make the insertion of all contracts batched
        for contract in contracts {
            insert_contract(&mut tx, contract).await?;
        }

        // One batch so the entity statistics trigger runs only once
        insert_contract_entities_batch(&mut tx, entities).await?;

        tx.commit().await
    }
}

async fn delete_contracts_batch(
    tx: &mut PgConnection,
    contracts: &[Contract],
) -> Result<(), sqlx::Error> {
    let ids: Vec<i64> = contracts
        .iter()
        .map(|contract| contract.id as i64)
        .collect();

    // ON DELETE CASCADE also deletes every row of these contracts in the relationship tables
    sqlx::query("DELETE FROM contracts WHERE id = ANY($1)")
        .bind(&ids)
        .execute(&mut *tx)
        .await?;

    Ok(())
}

async fn insert_contract(tx: &mut PgConnection, contract: &Contract) -> Result<(), sqlx::Error> {
    sqlx::query!(
            r#"
            INSERT INTO contracts (
                id, procedure_type, publication_date, signing_date,
                object_brief_description, initial_contractual_price, description, cpvs, regime,
                contract_status, non_written_contract_justification_types, contract_types,
                execution_deadline_days, execution_places, contract_fundamentation_type,
                contracting_procedure_url, announcement_id, direct_award_fundamentation_type,
                observations, end_of_contract_type, close_date, total_effective_price,
                causes_deadline_change, causes_price_change, estimated_base_price,
                award_decision_date, framework_agreement_description, special_measures,
                ambient_criteria, documents
            ) VALUES (
                $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21, $22, $23,
                $24, $25, $26, $27, $28, $29, $30
            ) ON CONFLICT (id) DO NOTHING
            "#,
            contract.id as i64,
            contract.procedure_type as Option<ProcedureType>,
            contract.publication_date.to_sqlx() as Date,
            contract.signing_date.map(|date| date.to_sqlx()) as Option<Date>,
            contract.object_brief_description,
            contract.initial_contractual_price.0 as i64,
            contract.description,
            Json(&contract.cpvs) as _,
            contract.regime,
            contract.contract_status,
            &contract.non_written_contract_justification_types,
            &contract.contract_types as &[ContractType],
            contract.execution_deadline_days as i32,
            Json(&contract.execution_places) as _,
            contract.contract_fundamentation_type,
            contract.contracting_procedure_url,
            contract.announcement_id.map(|id| id as i64),
            contract.direct_award_fundamentation_type,
            contract.observations,
            contract.end_of_contract_type,
            contract.close_date.map(|date| date.to_sqlx()) as Option<Date>,
            contract.total_effective_price.as_ref().map(|price| price.0 as i64),
            contract.causes_deadline_change,
            contract.causes_price_change,
            contract.estimated_base_price.as_ref().map(|price| price.0 as i64),
            contract.award_decision_date.map(|date| date.to_sqlx()) as Option<Date>,
            contract.framework_agreement_description,
            contract.special_measures,
            contract.ambient_criteria,
            contract.documents.as_ref().map(Json) as _
        )
        .execute(&mut *tx)
        .await?;

    let contract_id = contract.id as i64;

    for entity in &contract.contestants {
        sqlx::query!(
                "INSERT INTO contract_contestants (contract_id, entity_id, nif, description) VALUES ($1, $2, $3, $4)",
                contract_id,
                entity.id,
                entity.nif,
                entity.description
            )
            .execute(&mut *tx)
            .await?;
    }

    for entity in &contract.invitees {
        sqlx::query!(
                "INSERT INTO contract_invitees (contract_id, entity_id, nif, description) VALUES ($1, $2, $3, $4)",
                contract_id,
                entity.id,
                entity.nif,
                entity.description
            )
            .execute(&mut *tx)
            .await?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use sqlx::{PgPool, types::Json};

    use crate::{
        Contract, ContractEntity, ContractSource, ContractType, CpvCode, Currency, Document,
        Entity, ProcedureType,
        db::{ContractDatabase, ContractRole},
        location::{Country, ExecutionPlace, Municipality},
    };

    #[sqlx::test(migrations = "../../migrations")]
    async fn enum_labels_decode_from_sqlx_and_json(pg_pool: PgPool) -> sqlx::Result<()> {
        let contract_types = "SELECT t FROM unnest(enum_range(NULL::contract_type)) t";
        let procedure_types = "SELECT t FROM unnest(enum_range(NULL::procedure_type)) t";
        let contract_types_json =
            "SELECT to_json(t) FROM unnest(enum_range(NULL::contract_type)) t";
        let procedure_types_json =
            "SELECT to_json(t) FROM unnest(enum_range(NULL::procedure_type)) t";

        sqlx::query_scalar::<_, ContractType>(contract_types)
            .fetch_all(&pg_pool)
            .await?;
        sqlx::query_scalar::<_, ProcedureType>(procedure_types)
            .fetch_all(&pg_pool)
            .await?;
        sqlx::query_scalar::<_, Json<ContractType>>(contract_types_json)
            .fetch_all(&pg_pool)
            .await?;
        sqlx::query_scalar::<_, Json<ProcedureType>>(procedure_types_json)
            .fetch_all(&pg_pool)
            .await?;

        Ok(())
    }

    #[sqlx::test(migrations = "../../migrations")]
    async fn test_db(pg_pool: PgPool) -> sqlx::Result<()> {
        let contract = Contract {
            id: 1,
            procedure_type: Some(ProcedureType::DirectAward),
            publication_date: jiff::civil::date(2023, 1, 15),
            signing_date: Some(jiff::civil::date(2023, 2, 1)),
            object_brief_description: "Test contract for software development".to_string(),
            initial_contractual_price: Currency(100000),
            description: Some("Detailed description of the contract".to_string()),
            contracting: vec![Entity {
                id: Some("123456789".to_string()),
                nif: Some("123456789".to_string()),
                description: "Test Contracting Entity".to_string(),
            }],
            contracted: vec![Entity {
                id: None,
                nif: None,
                description: "Test Contracted Entity".to_string(),
            }],
            cpvs: vec![CpvCode::parse("72000000-5").unwrap()],
            regime: Some("Public".to_string()),
            contract_status: Some("Active".to_string()),
            non_written_contract_justification_types: vec!["Emergency".to_string()],
            contract_types: vec![ContractType::GoodsAcquisition, ContractType::Other],
            execution_deadline_days: 90,
            execution_places: vec![
                ExecutionPlace::Municipality(Municipality::Oeiras),
                ExecutionPlace::Country(Country::Spain),
            ],
            contract_fundamentation_type: "Legal basis".to_string(),
            contestants: vec![
                Entity {
                    id: Some("123456789".to_string()),
                    nif: Some("123456789".to_string()),
                    description: "Test Contracting Entity".to_string(),
                },
                Entity {
                    id: Some("p-7".to_string()),
                    nif: None,
                    description: "Test Contestant Entity".to_string(),
                },
            ],
            invitees: vec![],
            documents: Some(vec![Document {
                id: 1,
                description: "Contract specification document".to_string(),
            }]),
            contracting_procedure_url: Some("https://example.com/procedure".to_string()),
            announcement_id: Some(12345),
            direct_award_fundamentation_type: Some("Urgency".to_string()),
            observations: Some("Additional observations".to_string()),
            end_of_contract_type: Some("Completion".to_string()),
            close_date: Some(jiff::civil::date(2023, 5, 1)),
            total_effective_price: Some(Currency(95000)),
            causes_deadline_change: Some("Technical delays".to_string()),
            causes_price_change: Some("Scope reduction".to_string()),
            estimated_base_price: Some(Currency(120000)),
            award_decision_date: Some(jiff::civil::date(2023, 1, 20)),
            framework_agreement_description: Some("Framework agreement".to_string()),
            special_measures: Some("PRR".to_string()),
            ambient_criteria: true,
        };

        let db = ContractDatabase::new(pg_pool);

        assert_eq!(None, db.get_contract(contract.id).await?);

        let entity = |role, entity: &Entity| ContractEntity {
            contract_id: contract.id,
            role,
            entity: entity.clone(),
            portal_id: None,
            source: ContractSource::BasePortal,
            country: None,
            region: None,
            entity_type: None,
            activity: None,
            sme: None,
        };
        let entities = [
            entity(ContractRole::Contracting, &contract.contracting[0]),
            entity(ContractRole::Contracted, &contract.contracted[0]),
        ];
        db.insert_batch(std::slice::from_ref(&contract), &entities)
            .await?;

        let mut expected = contract.clone();
        expected.contestants[1].id = None;
        let contract_from_db = db.get_contract(contract.id).await?;
        assert_eq!(Some(expected), contract_from_db);

        db.delete_all_contracts().await?;

        assert_eq!(None, db.get_contract(contract.id).await?);

        Ok(())
    }
}
