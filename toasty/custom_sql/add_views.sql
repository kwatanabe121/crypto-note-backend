-- create views
CREATE VIEW "latest_node_revisions" AS
SELECT
    "nodes"."id" AS "node_id",
    "nodes"."vault_id" AS "vault_id",
    "vaults"."current_vault_key_id" AS "vault_key_id",
    "nodes"."parent_id" AS "parent_id",
    "nodes"."kind" AS "kind",
    "nodes"."created_at" AS "created_at",
    "node_revisions"."created_at" AS "updated_at",
    "node_revisions"."id" AS "revision_id",
    "node_revisions"."serial_number" AS "serial_number",
    "metadata"."id" AS "metadata_id",
    "contents"."id" AS "content_id",
    "metadata_payloads"."id" AS "metadata_payload_id",
    "metadata_payloads"."payload" AS "metadata_payload",
    "content_payloads"."id" AS "content_payload_id"
FROM
    "nodes"
    JOIN "node_revisions" ON "nodes"."id" = "node_revisions"."node_id"
    AND "node_revisions"."serial_number" = (
        SELECT max("nr"."serial_number")
        FROM "node_revisions" AS "nr"
        WHERE
            "nr"."node_id" = "node_revisions"."node_id"
    )
    LEFT JOIN "vaults" ON "vaults"."id" = "nodes"."vault_id"
    LEFT JOIN "metadata" ON "metadata"."id" = "node_revisions"."metadata_id"
    LEFT JOIN "contents" ON "contents"."id" = "node_revisions"."content_id"
    LEFT JOIN "metadata_payloads" ON "metadata_payloads"."metadata_id" = "metadata"."id"
    AND "metadata_payloads"."vault_key_id" = "vaults"."current_vault_key_id"
    LEFT JOIN "content_payloads" ON "content_payloads"."content_id" = "contents"."id"
    AND "content_payloads"."vault_key_id" = "vaults"."current_vault_key_id";