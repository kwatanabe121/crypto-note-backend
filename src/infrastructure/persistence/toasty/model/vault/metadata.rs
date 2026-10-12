use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::metadata_payloads::MetadataPayloadsRecord;

#[derive(Debug, toasty::Model)]
#[table = "metadata"]
pub struct MetadataRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[auto]
    created_at: jiff::Timestamp,

    // relations
    #[has_many(pair = metadata)]
    payloads: toasty::Deferred<Vec<MetadataPayloadsRecord>>,
}
