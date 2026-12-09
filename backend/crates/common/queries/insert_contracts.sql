WITH input AS (
    SELECT (value->>'id')::bigint AS id, value AS contract FROM json_array_elements($1::json)
),
inserted_contracts AS (
    INSERT INTO contracts
    SELECT c.*
    FROM input, json_populate_record(NULL::contracts, contract) c
    ON CONFLICT (id) DO NOTHING
),
inserted_contestants AS (
    INSERT INTO contract_contestants (contract_id, entity_id, nif, description)
    SELECT input.id, e.id, e.nif, e.description
    FROM input, json_to_recordset(contract->'contestants') AS e (id text, nif text, description text)
)
INSERT INTO contract_invitees (contract_id, entity_id, nif, description)
SELECT input.id, e.id, e.nif, e.description
FROM input, json_to_recordset(contract->'invitees') AS e (id text, nif text, description text)
