use because::Context;
use bytes::Bytes;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use std::io::Cursor;
use std::io::Read;
use std::io::Write;
use std::path::Path;
use tokio::fs;

use crate::error::{Message, Result};

const CACHE: &str = "cache";

/// Get a cached value.
pub async fn get(name: &str, url: &str) -> Result<Bytes> {
    let cache = Path::new(CACHE);

    if !cache.is_dir() {
        fs::create_dir_all(cache)
            .await
            .with_context(|| Message::Creating { path: cache.into() })?;
    }

    let cache_path = cache.join(name).with_extension("gz");
    let reading = || Message::Reading {
        path: cache_path.clone(),
    };

    if cache_path.is_file() {
        let bytes = fs::read(&cache_path).await.with_context(reading)?;
        let mut reader = GzDecoder::new(Cursor::new(bytes));
        let mut out = Vec::new();
        reader.read_to_end(&mut out).with_context(reading)?;
        return Ok(out.into());
    }

    let downloading = || Message::Downloading { url: url.into() };
    let res = reqwest::get(url).await.with_context(downloading)?;
    let bytes = res.bytes().await.with_context(downloading)?;

    let compressing = || Message::Compressing { name: name.into() };
    let options = Default::default();
    let mut writer = GzEncoder::new(Vec::new(), options);
    writer.write_all(&bytes[..]).with_context(compressing)?;
    let encoded = writer.finish().with_context(compressing)?;

    fs::write(&cache_path, encoded)
        .await
        .with_context(|| Message::Writing {
            path: cache_path.clone(),
        })?;

    Ok(bytes)
}
