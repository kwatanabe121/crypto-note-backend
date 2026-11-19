CREATE TABLE "s3_upload_tasks" (
    "id" UUID NOT NULL,
    "bucket" TEXT NOT NULL,
    "object_key" TEXT NOT NULL,
    "payload_size" BIGINT NOT NULL,
    "owner_user_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE UNIQUE INDEX "index_s3_upload_tasks_by_bucket_and_object_key" ON "s3_upload_tasks" ("bucket", "object_key");

CREATE TABLE "challenges" (
    "id" UUID NOT NULL,
    "challenge" BYTEA NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "expires_at" TIMESTAMPTZ(6) NOT NULL,
    "revoked_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id")
);

CREATE TABLE "nodes" (
    "id" UUID NOT NULL,
    "vault_id" UUID NOT NULL,
    "parent_id" UUID,
    "kind" VARCHAR(256) NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_nodes_by_vault_id" ON "nodes" ("vault_id");

CREATE INDEX "index_nodes_by_parent_id" ON "nodes" ("parent_id");

CREATE TABLE "metadata" (
    "id" UUID NOT NULL,
    "node_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_metadata_by_node_id" ON "metadata" ("node_id");

CREATE TABLE "node_revisions" (
    "id" UUID NOT NULL,
    "node_id" UUID NOT NULL,
    "serial_number" BIGINT NOT NULL,
    "metadata_id" UUID NOT NULL,
    "content_id" UUID,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE UNIQUE INDEX "index_node_revisions_by_node_id_and_serial_number" ON "node_revisions" ("node_id", "serial_number");

CREATE UNIQUE INDEX "index_node_revisions_by_metadata_id_and_content_id" ON "node_revisions" ("metadata_id", "content_id");

CREATE INDEX "index_node_revisions_by_node_id" ON "node_revisions" ("node_id");

CREATE INDEX "index_node_revisions_by_metadata_id" ON "node_revisions" ("metadata_id");

CREATE INDEX "index_node_revisions_by_content_id" ON "node_revisions" ("content_id");

CREATE TABLE "vault_keys" (
    "id" UUID NOT NULL,
    "vault_id" UUID NOT NULL,
    "vault_name" BYTEA NOT NULL,
    "sign_key_seed_wrap" BYTEA NOT NULL,
    "sign_public_key" BYTEA NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_vault_keys_by_vault_id" ON "vault_keys" ("vault_id");

CREATE TABLE "metadata_payloads" (
    "id" UUID NOT NULL,
    "metadata_id" UUID NOT NULL,
    "vault_key_id" UUID NOT NULL,
    "payload" BYTEA NOT NULL,
    "payload_size" BIGINT NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_metadata_payloads_by_metadata_id" ON "metadata_payloads" ("metadata_id");

CREATE INDEX "index_metadata_payloads_by_vault_key_id" ON "metadata_payloads" ("vault_key_id");

CREATE TABLE "vaults" (
    "id" UUID NOT NULL,
    "owner_user_id" UUID NOT NULL,
    "current_vault_key_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_vaults_by_owner_user_id" ON "vaults" ("owner_user_id");

CREATE INDEX "index_vaults_by_current_vault_key_id" ON "vaults" ("current_vault_key_id");

CREATE TABLE "passkeys" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "encrypted_name" BYTEA NOT NULL,
    "name_encryption_user_master_key_id" UUID NOT NULL,
    "credential_id" BYTEA NOT NULL,
    "cred_data" TEXT NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "last_used_at" TIMESTAMPTZ(6),
    "revoked_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id")
);

CREATE INDEX "index_passkeys_by_user_id" ON "passkeys" ("user_id");

CREATE INDEX "index_passkeys_by_name_encryption_user_master_key_id" ON "passkeys" (
    "name_encryption_user_master_key_id"
);

CREATE UNIQUE INDEX "index_passkeys_by_credential_id" ON "passkeys" ("credential_id");

CREATE TABLE "users" (
    "id" UUID NOT NULL,
    "email" VARCHAR(256) NOT NULL,
    "current_user_master_key_id" UUID NOT NULL,
    "data_limit" BIGINT NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE UNIQUE INDEX "index_users_by_email" ON "users" ("email");

CREATE INDEX "index_users_by_current_user_master_key_id" ON "users" ("current_user_master_key_id");

CREATE TABLE "contents" (
    "id" UUID NOT NULL,
    "node_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_contents_by_node_id" ON "contents" ("node_id");

CREATE TABLE "content_payloads" (
    "id" UUID NOT NULL,
    "content_id" UUID NOT NULL,
    "vault_key_id" UUID NOT NULL,
    "payload_size" BIGINT NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_content_payloads_by_content_id" ON "content_payloads" ("content_id");

CREATE INDEX "index_content_payloads_by_vault_key_id" ON "content_payloads" ("vault_key_id");

CREATE TABLE "user_master_keys" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_user_master_keys_by_user_id" ON "user_master_keys" ("user_id");

CREATE TABLE "user_master_key_wraps" (
    "id" UUID NOT NULL,
    "user_master_key_id" UUID NOT NULL,
    "wrapper_passkey_id" UUID NOT NULL,
    "key_wrap" BYTEA NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "revoked_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id")
);

CREATE INDEX "index_user_master_key_wraps_by_user_master_key_id" ON "user_master_key_wraps" ("user_master_key_id");

CREATE INDEX "index_user_master_key_wraps_by_wrapper_passkey_id" ON "user_master_key_wraps" ("wrapper_passkey_id");

CREATE TABLE "vault_key_wraps" (
    "id" UUID NOT NULL,
    "vault_key_id" UUID NOT NULL,
    "wrapper_user_master_key_id" UUID NOT NULL,
    "key_wrap" BYTEA NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "revoked_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id")
);

CREATE INDEX "index_vault_key_wraps_by_vault_key_id" ON "vault_key_wraps" ("vault_key_id");

CREATE INDEX "index_vault_key_wraps_by_wrapper_user_master_key_id" ON "vault_key_wraps" ("wrapper_user_master_key_id");

CREATE TABLE "user_sessions" (
    "id" UUID NOT NULL,
    "passkey_id" UUID NOT NULL,
    "token_hash" BYTEA NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "expires_at" TIMESTAMPTZ(6) NOT NULL,
    "revoked_at" TIMESTAMPTZ(6),
    "last_seen_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id")
);

CREATE INDEX "index_user_sessions_by_passkey_id" ON "user_sessions" ("passkey_id");

CREATE UNIQUE INDEX "index_user_sessions_by_token_hash" ON "user_sessions" ("token_hash");

CREATE TABLE "webauthn_requests" (
    "id" UUID NOT NULL,
    "token_hash" BYTEA NOT NULL,
    "kind" VARCHAR(256) NOT NULL,
    "status" VARCHAR(256) NOT NULL,
    "state" BYTEA NOT NULL,
    "expires_at" TIMESTAMPTZ(6) NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE UNIQUE INDEX "index_webauthn_requests_by_token_hash" ON "webauthn_requests" ("token_hash");

CREATE TABLE "s3_deletion_tasks" (
    "id" UUID NOT NULL,
    "bucket" TEXT NOT NULL,
    "object_key" TEXT NOT NULL,
    "payload_size" BIGINT NOT NULL,
    "owner_user_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE UNIQUE INDEX "index_s3_deletion_tasks_by_bucket_and_object_key" ON "s3_deletion_tasks" ("bucket", "object_key");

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

-- create views
CREATE VIEW "latest_node_revisions" AS
SELECT
    "nodes"."id" AS "node_id",
    "nodes"."vault_id" AS "vault_id",
    "vaults"."current_vault_key_id" AS "vault_key_id",
    "nodes"."parent_id" AS "parent_id",
    "nodes"."kind" AS "kind",
    "nodes"."created_at" AS "created_at",
    "contents"."created_at" AS "updated_at",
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