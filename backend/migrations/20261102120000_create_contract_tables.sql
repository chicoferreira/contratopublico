CREATE TYPE contract_type AS ENUM (
    'goods_acquisition',
    'services_acquisition',
    'public_works_concession',
    'public_services_concession',
    'public_works',
    'goods_lease',
    'partnership',
    'other'
);

CREATE TYPE procedure_type AS ENUM (
    'direct_award',
    'direct_award_rural_fires',
    'simplified_direct_award',
    'simplified_direct_award_special_measures',
    'prior_consultation',
    'prior_consultation_rural_fires',
    'simplified_prior_consultation',
    'public_tender',
    'simplified_public_tender',
    'restricted_tender',
    'simplified_restricted_tender',
    'negotiated_procedure',
    'competitive_dialogue',
    'innovation_partnership',
    'framework_agreement_art_258',
    'framework_agreement_art_259',
    'goods_provision',
    'social_and_other_specific_services',
    'simplified_design_contest',
    'simplified_ideas_contest',
    'special_sectors_exemption',
    'excluded_contracting'
);

CREATE TYPE contract_role AS ENUM ('contracting', 'contracted');

CREATE TYPE contract_source AS ENUM ('base_portal', 'base_api');

CREATE TABLE documents (
    id BIGINT PRIMARY KEY,
    description TEXT NOT NULL
);

CREATE TABLE contracts (
    id BIGINT PRIMARY KEY,
    procedure_type procedure_type,
    publication_date DATE NOT NULL,
    signing_date DATE,
    object_brief_description TEXT NOT NULL,
    initial_contractual_price BIGINT NOT NULL, -- Currency in cents
    description TEXT,
    cpvs JSONB NOT NULL,
    regime TEXT,
    contract_status TEXT,
    non_written_contract_justification_types TEXT[] NOT NULL,
    contract_types contract_type[] NOT NULL,
    execution_deadline_days INTEGER NOT NULL,
    execution_places JSONB NOT NULL,
    contract_fundamentation_type TEXT NOT NULL,
    contracting_procedure_url TEXT,
    announcement_id BIGINT,
    direct_award_fundamentation_type TEXT,
    observations TEXT,
    end_of_contract_type TEXT,
    close_date DATE,
    total_effective_price BIGINT, -- Currency in cents
    causes_deadline_change TEXT,
    causes_price_change TEXT,
    estimated_base_price BIGINT, -- Currency in cents
    award_decision_date DATE,
    framework_agreement_description TEXT,
    special_measures TEXT,
    ambient_criteria BOOLEAN NOT NULL
);

CREATE INDEX idx_contracts_pubdate_cover
    ON contracts (publication_date)
    INCLUDE (initial_contractual_price);

-- Relationship tables for many-to-many fields on Contract
CREATE TABLE contract_entities (
    contract_id BIGINT NOT NULL REFERENCES contracts(id) ON DELETE CASCADE,
    role contract_role NOT NULL,
    entity_id TEXT,
    nif TEXT,
    description TEXT NOT NULL,
    portal_id BIGINT,
    source contract_source NOT NULL,
    country TEXT,
    region TEXT,
    entity_type TEXT,
    activity TEXT,
    sme BOOLEAN,
    -- Copied from contracts
    publication_date DATE NOT NULL,
    price BIGINT NOT NULL, -- Currency in cents
    contract_types contract_type[] NOT NULL,
    procedure_type procedure_type
);
CREATE INDEX idx_contract_entities_contract ON contract_entities(contract_id);
CREATE INDEX idx_contract_entities_biggest ON contract_entities (entity_id, role, price DESC);
CREATE INDEX idx_contract_entities_recent ON contract_entities (entity_id, role, publication_date DESC);
CREATE INDEX idx_contract_entities_details
    ON contract_entities (entity_id, (source = 'base_api') DESC, publication_date DESC, contract_id DESC);

CREATE TABLE entity_daily (
    entity_id TEXT NOT NULL,
    role contract_role NOT NULL,
    publication_date DATE NOT NULL,
    count BIGINT NOT NULL,
    amount BIGINT NOT NULL, -- Currency in cents
    PRIMARY KEY (entity_id, role, publication_date) INCLUDE (count, amount)
);

CREATE TABLE entity_contract_types (
    entity_id TEXT NOT NULL,
    role contract_role NOT NULL,
    contract_type contract_type NOT NULL,
    count BIGINT NOT NULL,
    amount BIGINT NOT NULL, -- Currency in cents
    PRIMARY KEY (entity_id, role, contract_type)
);

CREATE TABLE entity_procedure_types (
    entity_id TEXT NOT NULL,
    role contract_role NOT NULL,
    procedure_type procedure_type,
    count BIGINT NOT NULL,
    amount BIGINT NOT NULL, -- Currency in cents
    UNIQUE NULLS NOT DISTINCT (entity_id, role, procedure_type)
);

CREATE TABLE entity_names (
    entity_id TEXT NOT NULL,
    description TEXT NOT NULL,
    count BIGINT NOT NULL,
    PRIMARY KEY (entity_id, description)
);

CREATE TABLE entity_portal_ids (
    entity_id TEXT NOT NULL,
    portal_id BIGINT NOT NULL,
    count BIGINT NOT NULL,
    PRIMARY KEY (entity_id, portal_id)
);

CREATE TABLE entity_counterparties (
    entity_id TEXT NOT NULL,
    role contract_role NOT NULL,
    counterparty_id TEXT NOT NULL,
    count BIGINT NOT NULL,
    amount BIGINT NOT NULL, -- Currency in cents
    PRIMARY KEY (entity_id, role, counterparty_id)
);
CREATE INDEX idx_entity_counterparties_biggest
    ON entity_counterparties (entity_id, role, amount DESC, counterparty_id) INCLUDE (count);
CREATE INDEX idx_entity_counterparties_frequent
    ON entity_counterparties (entity_id, role, count DESC, counterparty_id) INCLUDE (amount);

CREATE FUNCTION update_entity_statistics() RETURNS trigger AS $$
DECLARE
    sign BIGINT := CASE TG_OP WHEN 'INSERT' THEN 1 ELSE -1 END;
BEGIN
    IF TG_OP = 'TRUNCATE' THEN
        TRUNCATE entity_daily, entity_contract_types, entity_procedure_types, entity_names, entity_portal_ids,
            entity_counterparties, entity_details;
        RETURN NULL;
    END IF;

    INSERT INTO entity_daily AS t (entity_id, role, publication_date, count, amount)
    SELECT entity_id, role, publication_date, sign * count(*), sign * sum(price)
    FROM changed
    WHERE entity_id IS NOT NULL
    GROUP BY entity_id, role, publication_date
    ON CONFLICT (entity_id, role, publication_date)
    DO UPDATE SET count = t.count + excluded.count, amount = t.amount + excluded.amount;

    INSERT INTO entity_contract_types AS t (entity_id, role, contract_type, count, amount)
    SELECT entity_id, role, contract_type, sign * count(*), sign * sum(price)
    FROM changed, unnest(contract_types) AS contract_type
    WHERE entity_id IS NOT NULL
    GROUP BY entity_id, role, contract_type
    ON CONFLICT (entity_id, role, contract_type)
    DO UPDATE SET count = t.count + excluded.count, amount = t.amount + excluded.amount;

    INSERT INTO entity_procedure_types AS t (entity_id, role, procedure_type, count, amount)
    SELECT entity_id, role, procedure_type, sign * count(*), sign * sum(price)
    FROM changed
    WHERE entity_id IS NOT NULL
    GROUP BY entity_id, role, procedure_type
    ON CONFLICT (entity_id, role, procedure_type)
    DO UPDATE SET count = t.count + excluded.count, amount = t.amount + excluded.amount;

    INSERT INTO entity_names AS t (entity_id, description, count)
    SELECT entity_id, description, sign * count(*)
    FROM changed
    WHERE entity_id IS NOT NULL
    GROUP BY entity_id, description
    ON CONFLICT (entity_id, description)
    DO UPDATE SET count = t.count + excluded.count;

    INSERT INTO entity_portal_ids AS t (entity_id, portal_id, count)
    SELECT entity_id, portal_id, sign * count(*)
    FROM changed
    WHERE entity_id IS NOT NULL AND portal_id IS NOT NULL
    GROUP BY entity_id, portal_id
    ON CONFLICT (entity_id, portal_id)
    DO UPDATE SET count = t.count + excluded.count;

    INSERT INTO entity_counterparties AS t (entity_id, role, counterparty_id, count, amount)
    SELECT a.entity_id, a.role, b.entity_id, sign * count(*), sign * sum(a.price)
    FROM changed a
    JOIN changed b ON b.contract_id = a.contract_id AND b.role <> a.role
    WHERE a.entity_id IS NOT NULL AND b.entity_id IS NOT NULL
    GROUP BY a.entity_id, a.role, b.entity_id
    ON CONFLICT (entity_id, role, counterparty_id)
    DO UPDATE SET count = t.count + excluded.count, amount = t.amount + excluded.amount;

    DELETE FROM entity_details WHERE entity_id = ANY(ARRAY(SELECT entity_id FROM changed));

    INSERT INTO entity_details (entity_id, contract_id, nif, country, region, entity_type, activity, sme)
    SELECT best.*
    FROM (SELECT DISTINCT entity_id FROM changed) AS c, LATERAL (
        SELECT entity_id, contract_id, nif, country, region, entity_type, activity, sme
        FROM contract_entities e
        WHERE e.entity_id = c.entity_id
        ORDER BY source = 'base_api' DESC, publication_date DESC, contract_id DESC
        LIMIT 1
    ) AS best;

    IF TG_OP = 'DELETE' THEN
        DELETE FROM entity_daily t USING changed c
        WHERE t.count = 0
            AND (t.entity_id, t.role, t.publication_date) = (c.entity_id, c.role, c.publication_date);

        DELETE FROM entity_contract_types t USING changed c, unnest(c.contract_types) AS ct (contract_type)
        WHERE t.count = 0
            AND (t.entity_id, t.role, t.contract_type) = (c.entity_id, c.role, ct.contract_type);

        DELETE FROM entity_procedure_types t USING changed c
        WHERE t.count = 0
            AND (t.entity_id, t.role) = (c.entity_id, c.role)
            AND t.procedure_type IS NOT DISTINCT FROM c.procedure_type;

        DELETE FROM entity_names t USING changed c
        WHERE t.count = 0
            AND (t.entity_id, t.description) = (c.entity_id, c.description);

        DELETE FROM entity_portal_ids t USING changed c
        WHERE t.count = 0
            AND (t.entity_id, t.portal_id) = (c.entity_id, c.portal_id);

        DELETE FROM entity_counterparties t USING changed a
        JOIN changed b ON b.contract_id = a.contract_id AND b.role <> a.role
        WHERE t.count = 0
            AND (t.entity_id, t.role, t.counterparty_id) = (a.entity_id, a.role, b.entity_id);
    END IF;

    RETURN NULL;
END
$$ LANGUAGE plpgsql;

CREATE TRIGGER contract_entities_inserted AFTER INSERT ON contract_entities
REFERENCING NEW TABLE AS changed FOR EACH STATEMENT EXECUTE FUNCTION update_entity_statistics();

CREATE TRIGGER contract_entities_deleted AFTER DELETE ON contract_entities
REFERENCING OLD TABLE AS changed FOR EACH STATEMENT EXECUTE FUNCTION update_entity_statistics();

CREATE TRIGGER contract_entities_truncated AFTER TRUNCATE ON contract_entities
FOR EACH STATEMENT EXECUTE FUNCTION update_entity_statistics();

CREATE TABLE entity_details (
    entity_id TEXT PRIMARY KEY,
    contract_id BIGINT NOT NULL,
    nif TEXT,
    country TEXT,
    region TEXT,
    entity_type TEXT,
    activity TEXT,
    sme BOOLEAN
);

CREATE TABLE contract_contestants (
    contract_id BIGINT NOT NULL REFERENCES contracts(id) ON DELETE CASCADE,
    entity_id TEXT,
    nif TEXT,
    description TEXT NOT NULL
);
CREATE INDEX idx_contract_contestants_contract ON contract_contestants(contract_id);

CREATE TABLE contract_invitees (
    contract_id BIGINT NOT NULL REFERENCES contracts(id) ON DELETE CASCADE,
    entity_id TEXT,
    nif TEXT,
    description TEXT NOT NULL
);
CREATE INDEX idx_contract_invitees_contract ON contract_invitees(contract_id);

CREATE TABLE contract_documents (
    contract_id BIGINT NOT NULL REFERENCES contracts(id) ON DELETE CASCADE,
    document_id BIGINT NOT NULL REFERENCES documents(id),
    PRIMARY KEY (contract_id, document_id)
);
CREATE INDEX idx_contract_documents_document ON contract_documents(document_id);

CREATE MATERIALIZED VIEW contract_spent_daily AS
SELECT
    publication_date::date AS date,
    COUNT(*)::BIGINT AS count,
    COALESCE(SUM(initial_contractual_price) FILTER (WHERE initial_contractual_price > 0), 0)::BIGINT AS amount
FROM contracts
GROUP BY 1;

CREATE UNIQUE INDEX contract_daily_pk ON contract_spent_daily (date);
