WITH names AS (
    SELECT entity_id, array_agg(description ORDER BY count DESC, description) AS descriptions
    FROM entity_names
    WHERE entity_id = ANY($1)
    GROUP BY entity_id
)
SELECT json_build_object(
    'id', n.entity_id,
    'name', n.descriptions[1],
    'otherNames', n.descriptions[2:],
    'nif', d.nif,
    'country', d.country,
    'region', d.region,
    'entityType', d.entity_type,
    'activity', d.activity,
    'sme', d.sme,
    'contracting', CASE WHEN contracting.count IS NOT NULL THEN
        json_build_object('count', contracting.count, 'amount', contracting.amount)
    END,
    'contracted', CASE WHEN contracted.count IS NOT NULL THEN
        json_build_object('count', contracted.count, 'amount', contracted.amount)
    END,
    'total', json_build_object(
        'count', COALESCE(contracting.count, 0) + COALESCE(contracted.count, 0),
        'amount', COALESCE(contracting.amount, 0) + COALESCE(contracted.amount, 0)
    )
) AS "entity!: Json<SearchableEntity>"
FROM names n
LEFT JOIN entity_details d ON d.entity_id = n.entity_id
LEFT JOIN entity_totals contracting ON contracting.entity_id = n.entity_id AND contracting.role = 'contracting'
LEFT JOIN entity_totals contracted ON contracted.entity_id = n.entity_id AND contracted.role = 'contracted'
