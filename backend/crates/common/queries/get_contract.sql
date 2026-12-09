SELECT row_to_json(contract) AS "contract!: Json<Contract>"
FROM (
    SELECT
        contracts.*,
        (
            SELECT COALESCE(json_agg(e), '[]')
            FROM (
                SELECT entity_id AS id, nif, description
                FROM contract_entities
                WHERE contract_id = contracts.id AND role = 'contracting'
            ) e
        ) AS contracting,
        (
            SELECT COALESCE(json_agg(e), '[]')
            FROM (
                SELECT entity_id AS id, nif, description
                FROM contract_entities
                WHERE contract_id = contracts.id AND role = 'contracted'
            ) e
        ) AS contracted,
        (
            SELECT COALESCE(json_agg(e), '[]')
            FROM (
                SELECT
                    -- TODO(#95): link contestants and invitees without an entity page
                    (SELECT n.entity_id FROM entity_names n WHERE n.entity_id = c.entity_id LIMIT 1) AS id,
                    c.nif, c.description
                FROM contract_contestants c
                WHERE c.contract_id = contracts.id
            ) e
        ) AS contestants,
        (
            SELECT COALESCE(json_agg(e), '[]')
            FROM (
                SELECT
                    -- TODO(#95): link contestants and invitees without an entity page
                    (SELECT n.entity_id FROM entity_names n WHERE n.entity_id = c.entity_id LIMIT 1) AS id,
                    c.nif, c.description
                FROM contract_invitees c
                WHERE c.contract_id = contracts.id
            ) e
        ) AS invitees
    FROM contracts
    WHERE id = $1
) contract
