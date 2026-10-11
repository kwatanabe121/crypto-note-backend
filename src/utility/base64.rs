use base64::{DecodeError, Engine, engine::general_purpose::URL_SAFE_NO_PAD};

pub fn base64encode(data: Vec<u8>) -> String {
    URL_SAFE_NO_PAD.encode(data)
}

pub fn base64decode(string: String) -> Result<Vec<u8>, DecodeError> {
    URL_SAFE_NO_PAD.decode(string)
}
