# auth related tables

- users
    - id: uuid
    - email: varchar
    - name: varchar
    - display_name: varchar
    - current_user_master_key_id: uuid
    - created_at: timestamptz
    - updated_at: timestamptz

- passkeys
    - id: uuid
    - user_id: uuid
    - encrypted_name: bytea
    - name_encryption_user_master_key_id: uuid
    - credential_id: bytea unique
    - cred_data: text
    - created_at: timestamptz
    - last_used_at: timestamptz nullable
    - revoked_at: timestamptz nullable

- user_master_keys
    - id: uuid
    - user_id: uuid
    - created_at: timestamptz

- user_master_key_wraps
    - id: uuid
    - user_master_key_id: uuid
    - wrapper_passkey_id: uuid
    - key_wrap: bytea
    - created_at: timestamptz
    - revoked_at: timestamptz nullable

- webauthn_requests
    - id: uuid
    - token hash: bytea unique
    - kind: varchar (registration or authentication)
    - status: varchar (waiting or completed)
    - state: bytea
    - expires_at: timestamptz
    - created_at: timestamptz

- user_sessions
    - id: uuid
    - passkey_id: uuid
    - token_hash: bytea unique
    - created_at: timestamptz
    - expires_at: timestamptz
    - revoked_at: timestamptz nullable
    - last_seen_at: timestamptz






# vault related tables

- vaults
    - id: uuid
    - owner_user_id: uuid
    - current_vault_key_id: uuid
    - created_at: timestamptz
    - updated_at: timestamptz

- vault_keys
    - id: uuid
    - vault_id: uuid
    - vault_name: bytea
    - created_at: timestamptz

- vault_key_wraps
    - id: uuid
    - vault_key_id: uuid
    - wrapper_passkey_id: uuid nullable
    - wrapper_user_master_key_id: uuid nullable
    - wrapper_pbkdf_params: text nullable
    - key_wrap: bytea
    - created_at: timestamptz

- nodes
    - id: uuid
    - vault_id: uuid
    - current_revision_id: uuid
    - parent_id: uuid nullable
    - kind: varchar
    - created_at: timestamptz
    - updated_at: timestamptz

- node_revisions
    - id: uuid
    - node_id: uuid
    - serial_number: int
    - metadata_id: uuid
    - content_id: uuid nullable
    - created_at: timestamptz

- metadata
    - id: uuid
    - created_at: timestamptz

- metadata_payloads
    - id: uuid
    - metadata_id: uuid
    - vault_key_id: uuid
    - payload: bytea
    - created_at: timestamptz

- contents
    - id: uuid
    - created_at: timestamptz

- content_payloads
    - id: uuid
    - content_id: uuid
    - vault_key_id: uuid
    - num_of_chunks: int
    - created_at: timestamptz
