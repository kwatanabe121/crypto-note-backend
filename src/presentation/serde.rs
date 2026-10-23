pub mod bytearray_base64 {
    use serde::{Deserialize, Deserializer, Serializer};

    use crate::{
        usecase::port::persistence::dto::ByteArray,
        utility::base64::{base64decode, base64encode},
    };

    pub fn serialize<S>(bytes: &ByteArray, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&base64encode(bytes.clone()))
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<ByteArray, D::Error>
    where
        D: Deserializer<'de>,
    {
        let encoded = String::deserialize(deserializer)?;
        base64decode(encoded).map_err(serde::de::Error::custom)
    }
}
