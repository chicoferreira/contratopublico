SELECT d.entity_id AS id, (
    SELECT n.description
    FROM entity_names n
    WHERE n.entity_id = d.entity_id
    ORDER BY n.count DESC, n.description
    LIMIT 1
) AS "name!", d.nif
FROM entity_details d
WHERE d.entity_id = ANY($1)
