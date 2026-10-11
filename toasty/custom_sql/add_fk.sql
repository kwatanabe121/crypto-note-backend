-- Active: 1785736554139@@db@5432@crypto_note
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