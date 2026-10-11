use std::convert::Infallible;

use rand::TryRng;
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// ランダム値の生成
pub fn generate_random_bytes(size: usize) -> Result<Vec<u8>, Infallible> {
    let mut token: Vec<u8> = Vec::new();
    token.resize(size, 0);
    rand::rng().try_fill_bytes(&mut token)?;

    Ok(token)
}

/// 新規ランダムuuidの発行
pub fn generate_uuid() -> Uuid {
    Uuid::now_v7()
}

/// ハッシュの計算
pub fn hash(data: &Vec<u8>) -> [u8; 32] {
    Sha256::digest(data).into()
}
