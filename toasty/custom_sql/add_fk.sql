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
ADD CONSTRAINT fk_node_to_vault FOREIGN KEY ("vault_id") REFERENCES "vaults" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT fk_node_to_parent FOREIGN KEY ("parent_id") REFERENCES "nodes" ("id") ON UPDATE CASCADE ON DELETE CASCADE;

ALTER TABLE "node_revisions"
ADD CONSTRAINT fk_node_revision_to_node FOREIGN KEY ("node_id") REFERENCES "nodes" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT unique_node_id_and_serial_number UNIQUE ("node_id", "serial_number"),
ADD CONSTRAINT fk_node_revision_to_metadata FOREIGN KEY ("metadata_id") REFERENCES "metadata" ("id") ON UPDATE CASCADE ON DELETE RESTRICT,
ADD CONSTRAINT fk_node_revision_to_content FOREIGN KEY ("content_id") REFERENCES "contents" ("id") ON UPDATE CASCADE ON DELETE RESTRICT;

ALTER TABLE "metadata_payloads"
ADD CONSTRAINT fk_metadata_payload_to_metadata FOREIGN KEY ("metadata_id") REFERENCES "metadata" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT fk_metadata_payload_to_vault_key FOREIGN KEY ("vault_key_id") REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT;

ALTER TABLE "content_payloads"
ADD CONSTRAINT fk_content_payload_to_content FOREIGN KEY ("content_id") REFERENCES "contents" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT fk_content_payload_to_vault_key FOREIGN KEY ("vault_key_id") REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT;

ALTER TABLE "vaults"
ADD CONSTRAINT fk_vault_to_current_vault_key FOREIGN KEY ("current_vault_key_id") REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE RESTRICT DEFERRABLE INITIALLY DEFERRED,
ADD CONSTRAINT fk_vault_to_owner_user FOREIGN KEY ("owner_user_id") REFERENCES "users" ("id") ON UPDATE CASCADE ON DELETE CASCADE;

ALTER TABLE "vault_keys"
ADD CONSTRAINT fk_vault_key_to_vault FOREIGN KEY ("vault_id") REFERENCES "vaults" ("id") ON UPDATE CASCADE ON DELETE CASCADE DEFERRABLE INITIALLY DEFERRED;

ALTER TABLE "vault_key_wraps"
ADD CONSTRAINT fk_vault_key_wrap_to_vault_key FOREIGN KEY ("vault_key_id") REFERENCES "vault_keys" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT fk_vault_key_wrap_to_wrapper_passkey FOREIGN KEY ("wrapper_passkey_id") REFERENCES "passkeys" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT fk_vault_key_wrap_to_wrapper_user_master_key FOREIGN KEY ("wrapper_user_master_key_id") REFERENCES "user_master_keys" ("id") ON UPDATE CASCADE ON DELETE CASCADE,
ADD CONSTRAINT wrapper_option CHECK (
    num_nonnulls (
        "wrapper_passkey_id",
        "wrapper_user_master_key_id",
        "wrapper_pbkdf_params"
    ) = 1
);