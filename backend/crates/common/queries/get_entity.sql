WITH role_daily AS (
    SELECT r.role, (
        SELECT json_agg(d ORDER BY d.date)
        FROM (
            SELECT publication_date AS date, count, amount
            FROM entity_daily
            WHERE entity_id = $1 AND role = r.role
        ) d
    ) AS daily
    FROM unnest(enum_range(NULL::contract_role)) AS r(role)
),
listed_contracts AS (
    SELECT l.role, l.list, l.contract_id, l.price, l.publication_date, json_build_object(
        'id', c.id,
        'objectBriefDescription', c.object_brief_description,
        'initialContractualPrice', c.initial_contractual_price,
        'publicationDate', c.publication_date,
        'procedureType', c.procedure_type,
        'contractTypes', c.contract_types,
        'counterparties', (
            SELECT COALESCE(json_agg(json_build_object('id', o.entity_id, 'name', o.description)), '[]')
            FROM contract_entities o
            WHERE o.contract_id = l.contract_id AND o.role <> l.role
        )
    ) AS contract
    FROM role_daily r
    CROSS JOIN LATERAL (
        (
            SELECT 'biggest' AS list, contract_id, role, price, publication_date
            FROM contract_entities
            WHERE entity_id = $1 AND role = r.role
            ORDER BY price DESC, contract_id DESC
            LIMIT 5
        )
        UNION ALL
        (
            SELECT 'recent' AS list, contract_id, role, price, publication_date
            FROM contract_entities
            WHERE entity_id = $1 AND role = r.role
            ORDER BY publication_date DESC, contract_id DESC
            LIMIT 5
        )
    ) l
    JOIN contracts c ON c.id = l.contract_id
    WHERE r.daily IS NOT NULL
),
listed_counterparties AS (
    SELECT l.role, l.list, l.counterparty_id, l.count, l.amount, json_build_object(
        'id', l.counterparty_id,
        'nif', d.nif,
        'name', (
            SELECT n.description
            FROM entity_names n
            WHERE n.entity_id = l.counterparty_id
            ORDER BY n.count DESC, n.description
            LIMIT 1
        ),
        'location', d.location,
        'entityType', d.entity_type,
        'activity', d.activity,
        'sme', d.sme,
        'count', l.count,
        'amount', l.amount
    ) AS counterparty
    FROM role_daily r
    CROSS JOIN LATERAL (
        (
            SELECT 'biggest' AS list, role, counterparty_id, count, amount
            FROM entity_counterparties
            WHERE entity_id = $1 AND role = r.role
            ORDER BY amount DESC, counterparty_id
            LIMIT 20
        )
        UNION ALL
        (
            SELECT 'frequent' AS list, role, counterparty_id, count, amount
            FROM entity_counterparties
            WHERE entity_id = $1 AND role = r.role
            ORDER BY count DESC, counterparty_id
            LIMIT 20
        )
    ) l
    LEFT JOIN entity_details d ON d.entity_id = l.counterparty_id
    WHERE r.daily IS NOT NULL
),
roles AS (
    SELECT r.role, json_build_object(
        'daily', r.daily,
        'contractTypes', (
            SELECT COALESCE(json_agg(json_build_object(
                'type', contract_type, 'count', count, 'amount', amount
            ) ORDER BY count DESC, contract_type), '[]')
            FROM entity_contract_types
            WHERE entity_id = $1 AND role = r.role
        ),
        'procedureTypes', (
            SELECT COALESCE(json_agg(json_build_object(
                'type', procedure_type, 'count', count, 'amount', amount
            ) ORDER BY count DESC, procedure_type), '[]')
            FROM entity_procedure_types
            WHERE entity_id = $1 AND role = r.role
        ),
        'biggestContracts', (
            SELECT COALESCE(json_agg(contract ORDER BY price DESC, contract_id DESC), '[]')
            FROM listed_contracts
            WHERE role = r.role AND list = 'biggest'
        ),
        'recentContracts', (
            SELECT COALESCE(json_agg(contract ORDER BY publication_date DESC, contract_id DESC), '[]')
            FROM listed_contracts
            WHERE role = r.role AND list = 'recent'
        ),
        'counterpartyTotal', (
            SELECT json_build_object(
                'entities', count(*),
                'count', coalesce(sum(count), 0)::bigint,
                'amount', coalesce(sum(amount), 0)::bigint
            )
            FROM entity_counterparties
            WHERE entity_id = $1 AND role = r.role
        ),
        'biggestCounterparties', (
            SELECT COALESCE(json_agg(counterparty ORDER BY amount DESC, counterparty_id), '[]')
            FROM listed_counterparties
            WHERE role = r.role AND list = 'biggest'
        ),
        'frequentCounterparties', (
            SELECT COALESCE(json_agg(counterparty ORDER BY count DESC, counterparty_id), '[]')
            FROM listed_counterparties
            WHERE role = r.role AND list = 'frequent'
        ),
        'amountRank', (
            SELECT CASE WHEN count(*) < 1000 THEN count(*) + 1 END
            FROM (
                SELECT
                FROM entity_totals
                WHERE role = r.role
                    AND amount > (SELECT amount FROM entity_totals WHERE entity_id = $1 AND role = r.role)
                ORDER BY amount DESC -- Makes Postgres use the index instead of scanning the table
                LIMIT 1000
            ) above
        )
    ) AS statistics
    FROM role_daily r
    WHERE r.daily IS NOT NULL
)
SELECT json_build_object(
    'name', name.description,
    'nif', d.nif,
    'location', d.location,
    'entityType', d.entity_type,
    'activity', d.activity,
    'sme', d.sme,
    'foundNames', (
        SELECT json_agg(json_build_object('name', description, 'count', count) ORDER BY count DESC, description)
        FROM entity_names
        WHERE entity_id = $1
    ),
    'foundPortalIds', (
        SELECT COALESCE(json_agg(json_build_object('id', portal_id, 'count', count) ORDER BY count DESC, portal_id), '[]')
        FROM entity_portal_ids
        WHERE entity_id = $1
    ),
    'contracting', (SELECT statistics FROM roles WHERE role = 'contracting'),
    'contracted', (SELECT statistics FROM roles WHERE role = 'contracted')
) AS "entity!: Json<Entity>"
FROM (
    SELECT description
    FROM entity_names
    WHERE entity_id = $1
    ORDER BY count DESC, description
    LIMIT 1
) name
LEFT JOIN entity_details d ON d.entity_id = $1
