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

CREATE TABLE "user_master_keys" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id"),
    FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON DELETE CASCADE ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED
);

CREATE INDEX "index_user_master_keys_by_user_id" ON "user_master_keys" ("user_id");

ALTER TABLE "users"
ADD CONSTRAINT fk_users_user_master_keys FOREIGN KEY ("current_user_master_key_id") REFERENCES "user_master_keys" ("id") ON DELETE SET NULL ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED;

CREATE TABLE "passkeys" (
    "id" UUID NOT NULL,
    "user_id" UUID NOT NULL,
    "encrypted_name" BYTEA NOT NULL,
    "name_encryption_user_master_key_id" UUID NOT NULL,
    "credential_id" BYTEA NOT NULL,
    "passkey" TEXT NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "last_used_at" TIMESTAMPTZ(6),
    "revoked_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id"),
    FOREIGN KEY ("user_id") REFERENCES "users" ("id") ON DELETE CASCADE ON UPDATE CASCADE,
    FOREIGN KEY (
        "name_encryption_user_master_key_id"
    ) REFERENCES "user_master_keys" ("id") ON DELETE SET NULL ON UPDATE CASCADE
);

CREATE INDEX "index_passkeys_by_user_id" ON "passkeys" ("user_id");

CREATE INDEX "index_passkeys_by_name_encryption_user_master_key_id" ON "passkeys" (
    "name_encryption_user_master_key_id"
);

CREATE UNIQUE INDEX "index_passkeys_by_credential_id" ON "passkeys" ("credential_id");

CREATE TABLE "user_master_key_wraps" (
    "id" UUID NOT NULL,
    "user_master_key_id" UUID NOT NULL,
    "passkey_id" UUID NOT NULL,
    "key_wraps" BYTEA NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "revoked_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id"),
    FOREIGN KEY ("user_master_key_id") REFERENCES "user_master_keys" ("id") ON DELETE CASCADE ON UPDATE CASCADE,
    FOREIGN KEY ("passkey_id") REFERENCES "passkeys" ("id") ON DELETE CASCADE ON UPDATE CASCADE
);

CREATE INDEX "index_user_master_key_wraps_by_user_master_key_id" ON "user_master_key_wraps" ("user_master_key_id");

CREATE INDEX "index_user_master_key_wraps_by_passkey_id" ON "user_master_key_wraps" ("passkey_id");

CREATE TABLE "webauthn_requests" (
    "id" UUID NOT NULL,
    "kind" VARCHAR(256) NOT NULL,
    "status" VARCHAR(256) NOT NULL,
    "state" BYTEA NOT NULL,
    "expires_at" TIMESTAMPTZ(6) NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id")
);

CREATE TABLE "user_sessions" (
    "id" UUID NOT NULL,
    "passkey_id" UUID NOT NULL,
    "token_hash" BYTEA NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "expires_at" TIMESTAMPTZ(6) NOT NULL,
    "revoked_at" TIMESTAMPTZ(6),
    "last_seen_at" TIMESTAMPTZ(6),
    PRIMARY KEY ("id"),
    FOREIGN KEY ("passkey_id") REFERENCES "passkeys" ("id") ON DELETE CASCADE ON UPDATE CASCADE
);

CREATE INDEX "index_user_sessions_by_passkey_id" ON "user_sessions" ("passkey_id");

CREATE UNIQUE INDEX "index_user_sessions_by_token_hash" ON "user_sessions" ("token_hash");

CREATE TABLE "vaults" (
    "id" UUID NOT NULL,
    "encrypted_name" BYTEA NOT NULL,
    "name_encryption_vault_key_id" UUID NOT NULL,
    "owner_user_id" UUID NOT NULL,
    "current_vault_key_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id"),
    FOREIGN KEY ("owner_user_id") REFERENCES "users" ("id") ON DELETE CASCADE ON UPDATE CASCADE
);

CREATE INDEX "index_vaults_by_name_encryption_vault_key_id" ON "vaults" (
    "name_encryption_vault_key_id"
);

CREATE INDEX "index_vaults_by_owner_user_id" ON "vaults" ("owner_user_id");

CREATE INDEX "index_vaults_by_current_vault_key_id" ON "vaults" ("current_vault_key_id");

CREATE TABLE "vault_keys" (
    "id" UUID NOT NULL,
    "vault_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id"),
    FOREIGN KEY ("vault_id") REFERENCES "vaults" ("id") ON DELETE CASCADE ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED
);

CREATE INDEX "index_vault_keys_by_vault_id" ON "vault_keys" ("vault_id");

ALTER TABLE "vaults"
ADD CONSTRAINT fk_vaults_vault_keys FOREIGN KEY ("current_vault_key_id") REFERENCES "vault_keys" ("id") ON DELETE SET NULL ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED;

CREATE TABLE "vault_key_wraps" (
    "id" UUID NOT NULL,
    "vault_id" UUID NOT NULL,
    "source_passkey_id" UUID,
    "source_user_master_key_id" UUID,
    "source_vault_key_id" UUID,
    "source_pbkdf_params" TEXT,
    "key_wrap" BYTEA NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id"),
    FOREIGN KEY ("vault_id") REFERENCES "vaults" ("id") ON DELETE CASCADE ON UPDATE CASCADE,
    CHECK (
        num_nonnulls (
            "source_passkey_id",
            "source_user_master_key_id",
            "source_vault_key_id",
            "source_pbkdf_params"
        ) = 1
    )
);

CREATE INDEX "index_vault_key_wraps_by_vault_id" ON "vault_key_wraps" ("vault_id");

CREATE INDEX "index_vault_key_wraps_by_source_passkey_id" ON "vault_key_wraps" ("source_passkey_id");

CREATE INDEX "index_vault_key_wraps_by_source_user_master_key_id" ON "vault_key_wraps" ("source_user_master_key_id");

CREATE INDEX "index_vault_key_wraps_by_source_vault_key_id" ON "vault_key_wraps" ("source_vault_key_id");

CREATE TABLE "nodes" (
    "id" UUID NOT NULL,
    "vault_id" UUID NOT NULL,
    "encrypted_metadata" BYTEA NOT NULL,
    "metadata_encryption_vault_key_id" UUID NOT NULL,
    "current_revision_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    "updated_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id"),
    FOREIGN KEY ("vault_id") REFERENCES "vaults" ("id") ON DELETE CASCADE ON UPDATE CASCADE,
    FOREIGN KEY (
        "metadata_encryption_vault_key_id"
    ) REFERENCES "vault_keys" ("id") ON DELETE SET NULL ON UPDATE CASCADE
);

CREATE INDEX "index_nodes_by_vault_id" ON "nodes" ("vault_id");

CREATE INDEX "index_nodes_by_metadata_encryption_vault_key_id" ON "nodes" (
    "metadata_encryption_vault_key_id"
);

CREATE INDEX "index_nodes_by_current_revision_id" ON "nodes" ("current_revision_id");

CREATE TABLE "node_revisions" (
    "id" UUID NOT NULL,
    "content_hash" BYTEA NOT NULL,
    "node_id" UUID NOT NULL,
    "serial_number" BIGINT NOT NULL,
    "content_encryption_vault_key_id" UUID NOT NULL,
    "created_at" TIMESTAMPTZ(6) NOT NULL,
    PRIMARY KEY ("id"),
    FOREIGN KEY (
        "content_encryption_vault_key_id"
    ) REFERENCES "vault_keys" ("id") ON DELETE SET NULL ON UPDATE CASCADE,
    FOREIGN KEY ("node_id") REFERENCES "nodes" ("id") ON DELETE CASCADE ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED
);

CREATE UNIQUE INDEX "index_node_revisions_by_content_hash" ON "node_revisions" ("content_hash");

CREATE INDEX "index_node_revisions_by_node_id" ON "node_revisions" ("node_id");

CREATE INDEX "index_node_revisions_by_content_encryption_vault_key_id" ON "node_revisions" (
    "content_encryption_vault_key_id"
);

ALTER TABLE "nodes"
ADD CONSTRAINT fk_nodes_node_revisions FOREIGN KEY ("current_revision_id") REFERENCES "node_revisions" ("id") ON DELETE SET NULL ON UPDATE CASCADE DEFERRABLE INITIALLY DEFERRED;