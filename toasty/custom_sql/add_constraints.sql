--  contraints
ALTER TABLE "users"
ADD CONSTRAINT fk_user_to_current_user_master_key FOREIGN KEY ("current_user_master_key_id") REFERENCES "user_master_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE "user_master_keys"
ADD CONSTRAINT fk_user_master_key_to_user FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE "user_master_key_wraps"
ADD CONSTRAINT fk_user_master_key_wraps_to_user_master_key FOREIGN KEY ("user_master_key_id") REFERENCES "user_master_keys" ("id") ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
ADD CONSTRAINT fk_user_master_key_wraps_to_wrapper_passkey FOREIGN KEY ("wrapper_passkey_id") REFERENCES "passkeys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE "passkeys"
ADD CONSTRAINT fk_passkey_to_user FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
ADD CONSTRAINT fk_passkey_to_name_encryption_user_master_key FOREIGN KEY (
    "name_encryption_user_master_key_id"
) REFERENCES "user_master_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE "user_sessions"
ADD CONSTRAINT fk_user_session_to_passkey FOREIGN KEY ("passkey_id") REFERENCES "passkeys" ("id") ON UPDATE CASCADE ON DELETE CASCADE;

ALTER TABLE "nodes"
ADD COLUMN "const_directory" varchar(256) NOT NULL DEFAULT 'directory',
ADD CONSTRAINT check_const_directory_is_directory CHECK (
    "const_directory" = 'directory'
),
ADD CONSTRAINT fk_node_to_vault FOREIGN KEY ("vault_id") REFERENCES "vaults" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT composite_unique_id_and_vault_id UNIQUE ("vault_id", "id", "kind"),
ADD CONSTRAINT fk_node_to_parent FOREIGN KEY (
    "vault_id",
    "parent_id",
    "const_directory"
) REFERENCES "nodes" ("vault_id", "id", "kind") ON UPDATE RESTRICT ON DELETE CASCADE,
ADD CONSTRAINT check_parent_is_not_self CHECK ("parent_id" <> "id");

ALTER TABLE "metadata"
ADD CONSTRAINT fk_metadata_to_node FOREIGN KEY ("node_id") REFERENCES "nodes" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT unique_metadata_id_and_node_id UNIQUE ("id", "node_id");

ALTER TABLE "metadata_payloads"
ADD CONSTRAINT fk_metadata_payload_to_metadata FOREIGN KEY ("metadata_id") REFERENCES "metadata" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT fk_metadata_payload_to_vault_key FOREIGN KEY ("vault_key_id") REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT,
ADD CONSTRAINT unique_metadata_id_and_vault_key_id UNIQUE ("metadata_id", "vault_key_id");

ALTER TABLE "contents"
ADD CONSTRAINT fk_content_to_node FOREIGN KEY ("node_id") REFERENCES "nodes" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT unique_content_id_and_node_id UNIQUE ("id", "node_id");

ALTER TABLE "content_payloads"
ADD CONSTRAINT fk_content_payload_to_content FOREIGN KEY ("content_id") REFERENCES "contents" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT fk_content_payload_to_vault_key FOREIGN KEY ("vault_key_id") REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT,
ADD CONSTRAINT unique_content_id_and_vault_key_id UNIQUE ("content_id", "vault_key_id");

ALTER TABLE "node_revisions"
ADD CONSTRAINT fk_node_revision_to_node FOREIGN KEY ("node_id") REFERENCES "nodes" ("id") ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
ADD CONSTRAINT unique_node_id_and_serial_number UNIQUE ("node_id", "serial_number"),
ADD CONSTRAINT fk_node_revision_to_metadata FOREIGN KEY ("metadata_id", "node_id") REFERENCES "metadata" ("id", "node_id") ON UPDATE CASCADE ON DELETE RESTRICT,
ADD CONSTRAINT fk_node_revision_to_content FOREIGN KEY ("content_id", "node_id") REFERENCES "contents" ("id", "node_id") ON UPDATE CASCADE ON DELETE RESTRICT;

ALTER TABLE "vaults"
ADD CONSTRAINT fk_vault_to_current_vault_key FOREIGN KEY ("current_vault_key_id") REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT DEFERRABLE INITIALLY DEFERRED,
ADD CONSTRAINT fk_vault_to_owner_user FOREIGN KEY ("owner_user_id") REFERENCES "users" ("id") ON UPDATE CASCADE ON DELETE CASCADE;

ALTER TABLE "vault_keys"
ADD CONSTRAINT fk_vault_key_to_vault FOREIGN KEY ("vault_id") REFERENCES "vaults" ("id") ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE "vault_key_wraps"
ADD CONSTRAINT fk_vault_key_wrap_to_vault_key FOREIGN KEY ("vault_key_id") REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT fk_vault_key_wrap_to_wrapper_user_master_key FOREIGN KEY ("wrapper_user_master_key_id") REFERENCES "user_master_keys" ("id") ON UPDATE CASCADE ON DELETE CASCADE;

--  prevent cycle reference of node
CREATE OR REPLACE FUNCTION check_cycle_reference_on_nodes()
RETURNS TRIGGER AS $$
    DECLARE
        "cycle_reference_exists" BOOLEAN;
    BEGIN
        WITH RECURSIVE
            "ancestors" ("id") AS (
                VALUES (NEW."parent_id")

                UNION ALL

                SELECT "nodes"."parent_id"
                FROM "nodes"
                JOIN "ancestors" ON "nodes"."id" = "ancestors"."id"
                WHERE
                    "nodes"."id" <> NEW."id"
            )
            CYCLE "id" SET "is_cycle" USING path
            SELECT EXISTS (
                SELECT 1
                FROM "ancestors"
                WHERE "id" = NEW."id" OR "is_cycle"
            )
            INTO cycle_reference_exists;
        
        IF "cycle_reference_exists" THEN
            RAISE EXCEPTION 'cycle reference on nodes detected';
        END IF;

        RETURN NEW;
    END;

$$ LANGUAGE plpgsql;

CREATE TRIGGER check_no_cycle_reference_on_nodes BEFORE INSERT
OR
UPDATE OF "parent_id" ON "nodes" FOR EACH ROW
EXECUTE FUNCTION check_cycle_reference_on_nodes();