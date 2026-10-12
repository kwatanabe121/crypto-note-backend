use uuid::Uuid;

use crate::infrastructure::persistence::toasty::model::vault::content_payloads::ContentPayloadsRecord;

#[derive(Debug, toasty::Model)]
#[table = "contents"]
pub struct ContentsRecord {
    #[key]
    #[auto]
    id: Uuid,

    #[auto]
    created_at: jiff::Timestamp,

    // relations
    #[has_many(pair = content)]
    paylods: toasty::Deferred<Vec<ContentPayloadsRecord>>,
}
