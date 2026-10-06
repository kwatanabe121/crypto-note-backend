CREATE TABLE "vaults" (
    "id" UUID NOT NULL,
    "encrypted_name" BYTEA NOT NULL,
    "name_encryption_vault_key_id" UUID NOT NULL,
    "owner_user_id" UUID NOT NULL,
    "current_vault_key_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_vaults_by_name_encryption_vault_key_id" ON "vaults" (
    "name_encryption_vault_key_id"
);

CREATE INDEX "index_vaults_by_owner_user_id" ON "vaults" ("owner_user_id");

CREATE INDEX "index_vaults_by_current_vault_key_id" ON "vaults" ("current_vault_key_id");

CREATE TABLE "nodes" (
    "id" UUID NOT NULL,
    "vault_id" UUID NOT NULL,
    "encrypted_metadata" BYTEA NOT NULL,
    "metadata_encryption_vault_key_id" UUID NOT NULL,
    "current_revision_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_nodes_by_vault_id" ON "nodes" ("vault_id");

CREATE INDEX "index_nodes_by_metadata_encryption_vault_key_id" ON "nodes" (
    "metadata_encryption_vault_key_id"
);

CREATE INDEX "index_nodes_by_current_revision_id" ON "nodes" ("current_revision_id");

CREATE TABLE "vault_keys" (
    "id" UUID NOT NULL,
    "vault_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_vault_keys_by_vault_id" ON "vault_keys" ("vault_id");

CREATE TABLE "node_revisions" (
    "id" UUID NOT NULL,
    "content_hash" BYTEA NOT NULL,
    "node_id" UUID NOT NULL,
    "serial_number" BIGINT NOT NULL,
    "content_encryption_vault_key_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE UNIQUE INDEX "index_node_revisions_by_content_hash" ON "node_revisions" ("content_hash");

CREATE INDEX "index_node_revisions_by_node_id" ON "node_revisions" ("node_id");

CREATE INDEX "index_node_revisions_by_content_encryption_vault_key_id" ON "node_revisions" (
    "content_encryption_vault_key_id"
);

CREATE TABLE "user_master_keys" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_user_master_keys_by_user_id" ON "user_master_keys" ("user_id");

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

CREATE TABLE "vault_key_wraps" (
    "id" UUID NOT NULL,
    "vault_key_id" UUID NOT NULL,
    "source_passkey_id" UUID,
    "source_user_master_key_id" UUID,
    "source_pbkdf_params" TEXT,
    "key_wrap" BYTEA NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE INDEX "index_vault_key_wraps_by_vault_key_id" ON "vault_key_wraps" ("vault_key_id");

CREATE INDEX "index_vault_key_wraps_by_source_passkey_id" ON "vault_key_wraps" ("source_passkey_id");

CREATE INDEX "index_vault_key_wraps_by_source_user_master_key_id" ON "vault_key_wraps" ("source_user_master_key_id");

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

CREATE TABLE "user_master_key_wraps" (
    "id" UUID NOT NULL,
    "user_master_key_id" UUID NOT NULL,
    "source_passkey_id" UUID NOT NULL,
    "key_wrap" BYTEA NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "revoked_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id")
);

CREATE INDEX "index_user_master_key_wraps_by_user_master_key_id" ON "user_master_key_wraps" ("user_master_key_id");

CREATE INDEX "index_user_master_key_wraps_by_source_passkey_id" ON "user_master_key_wraps" ("source_passkey_id");

CREATE TABLE "users" (
    "id" UUID NOT NULL,
    "email" VARCHAR(256) NOT NULL,
    "name" VARCHAR(256) NOT NULL,
    "display_name" VARCHAR(256) NOT NULL,
    "current_user_master_key_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE UNIQUE INDEX "index_users_by_email" ON "users" ("email");

CREATE UNIQUE INDEX "index_users_by_name" ON "users" ("name");

CREATE INDEX "index_users_by_current_user_master_key_id" ON "users" ("current_user_master_key_id");

--  contraints
ALTER TABLE "users"
ADD CONSTRAINT fk_user_to_current_user_master_key FOREIGN KEY ("current_user_master_key_id") REFERENCES "user_master_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE "user_master_keys"
ADD CONSTRAINT fk_user_master_key_to_user FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE "user_master_key_wraps"
ADD CONSTRAINT fk_user_master_key_wraps_to_user_master_key FOREIGN KEY ("user_master_key_id") REFERENCES "user_master_keys" ("id") ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
ADD CONSTRAINT fk_user_master_key_wraps_to_source_passkey FOREIGN KEY ("source_passkey_id") REFERENCES "passkeys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE "passkeys"
ADD CONSTRAINT fk_passkey_to_user FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED,
ADD CONSTRAINT fk_passkey_to_name_encryption_user_master_key FOREIGN KEY (
    "name_encryption_user_master_key_id"
) REFERENCES "user_master_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE "user_sessions"
ADD CONSTRAINT fk_user_session_to_passkey FOREIGN KEY ("passkey_id") REFERENCES "passkeys" ("id") ON UPDATE CASCADE ON DELETE CASCADE;

ALTER TABLE "nodes"
ADD CONSTRAINT fk_node_to_vault FOREIGN KEY ("vault_id") REFERENCES "vaults" ("id") ON UPDATE CASCADE ON DELETE CASCADE;

ALTER TABLE "node_revisions"
ADD CONSTRAINT fk_node_revision_to_node FOREIGN KEY ("node_id") REFERENCES "nodes" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT fk_node_revision_to_content_encryption_vault_key FOREIGN KEY (
    "content_encryption_vault_key_id"
) REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT;

ALTER TABLE "vaults"
ADD CONSTRAINT fk_vault_to_name_encryption_vault_key FOREIGN KEY (
    "name_encryption_vault_key_id"
) REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT,
ADD CONSTRAINT fk_vault_to_current_vault_key FOREIGN KEY ("current_vault_key_id") REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT DEFERRABLE INITIALLY DEFERRED,
ADD CONSTRAINT fk_vault_to_owner_user FOREIGN KEY ("owner_user_id") REFERENCES "users" ("id") ON UPDATE CASCADE ON DELETE CASCADE;

ALTER TABLE "vault_keys"
ADD CONSTRAINT fk_vault_key_to_vault FOREIGN KEY ("vault_id") REFERENCES "vaults" ("id") ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE "vault_key_wraps"
ADD CONSTRAINT fk_vault_key_wrap_to_vault_key FOREIGN KEY ("vault_key_id") REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT fk_vault_key_wrap_to_source_passkey FOREIGN KEY ("source_passkey_id") REFERENCES "passkeys" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT fk_vault_key_wrap_to_source_user_master_key FOREIGN KEY ("source_user_master_key_id") REFERENCES "user_master_keys" ("id") ON UPDATE CASCADE ON DELETE CASCADE;