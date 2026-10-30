use crate::usecase::error::{Result, UsecaseError, ValidationError};

const PARSE_ERROR: UsecaseError = UsecaseError::Validation(ValidationError::OctetStreamParseError);

struct ByteArrayParser<'a> {
    body: &'a [u8],
    idx: usize,
}

impl<'a> ByteArrayParser<'a> {
    fn new(body: &'a [u8]) -> Self {
        Self { body, idx: 0 }
    }

    fn consume_byte(&mut self) -> Result<u8> {
        let byte = self.body.get(self.idx).ok_or(PARSE_ERROR)?.clone();
        self.idx += 1;

        Ok(byte)
    }

    fn consume_bytes_fixed_length<const N: usize>(&mut self) -> Result<[u8; N]> {
        let bytes: [u8; N] = self
            .body
            .get(self.idx..(self.idx + N))
            .ok_or(PARSE_ERROR)?
            .try_into()
            .map_err(|_| PARSE_ERROR)?;
        self.idx += N;

        Ok(bytes)
    }

    fn consume_bytes(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.idx.checked_add(n).ok_or(PARSE_ERROR)?;
        let bytes = self.body.get(self.idx..end).ok_or(PARSE_ERROR)?;
        self.idx = end;

        Ok(bytes)
    }

    fn has_more_bytes(&self) -> bool {
        self.idx < self.body.len()
    }
}

const U64_BYTES: usize = std::mem::size_of::<u64>();

struct OctetStreamParser<'a> {
    parser: ByteArrayParser<'a>,
    chunk_num: u64,
    consumed_chunk_num: u64,
}

impl<'a> OctetStreamParser<'a> {
    fn new(body: &'a [u8]) -> Result<Self> {
        let mut parser = ByteArrayParser::new(body);

        // バージョンとチャンク数取得
        let version = parser.consume_byte()?;
        let chunk_num = parser
            .consume_bytes_fixed_length::<U64_BYTES>()
            .map(|bytes| u64::from_be_bytes(bytes))?;

        // 現状バージョンは0のみ
        if version != 0 {
            return Err(PARSE_ERROR);
        }

        Ok(Self {
            parser,
            chunk_num,
            consumed_chunk_num: 0,
        })
    }

    fn consume_chunk(&mut self) -> Result<&'a [u8]> {
        // チャンクサイズ取得
        let chunk_size = self
            .parser
            .consume_bytes_fixed_length::<U64_BYTES>()
            .map(|bytes| u64::from_be_bytes(bytes))?;
        let chunk_size = usize::try_from(chunk_size).map_err(|_| PARSE_ERROR)?;

        // チャンクペイロード取得
        let chunk = self.parser.consume_bytes(chunk_size)?;

        self.consumed_chunk_num += 1;

        Ok(chunk)
    }

    pub fn parse(mut self) -> Result<Vec<&'a [u8]>> {
        let mut chunks = Vec::new();

        for _ in 0..self.chunk_num {
            let chunk = self.consume_chunk()?;
            chunks.push(chunk);
        }

        // チャンク数と終端チェック
        if self.consumed_chunk_num != self.chunk_num || self.parser.has_more_bytes() {
            return Err(PARSE_ERROR);
        }

        Ok(chunks)
    }
}

/// バイト列をjsonと一つのバイナリデータにパース
pub fn parse_body_into_string_and_bytes<'a>(body: &'a [u8]) -> Result<(&'a str, Option<&'a [u8]>)> {
    let chunks = OctetStreamParser::new(body)?.parse()?;
    if chunks.is_empty() || chunks.len() > 2 {
        return Err(PARSE_ERROR);
    }

    let string = std::str::from_utf8(chunks[0]).map_err(|_| PARSE_ERROR)?;
    let payload = if chunks.len() > 1 {
        Some(chunks[1])
    } else {
        None
    };

    Ok((string, payload))
}
