use because::Context;
use bytes::Bytes;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use std::io::Cursor;
use std::io::Read;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::fs;

use crate::error::{Message, Result};

const CACHE: &str = "cache";

/// Whether to download again what is already in the cache.
static REFRESH: AtomicBool = AtomicBool::new(false);

/// Download everything again instead of using what is in the cache.
pub fn refresh() {
    REFRESH.store(true, Ordering::Relaxed);
}

/// Get a cached value, or download it if it isn't cached or when
/// [`refresh`]ing.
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

    if cache_path.is_file() && !REFRESH.load(Ordering::Relaxed) {
        let bytes = fs::read(&cache_path).await.with_context(reading)?;
        let mut reader = GzDecoder::new(Cursor::new(bytes));
        let mut out = Vec::new();
        reader.read_to_end(&mut out).with_context(reading)?;
        return Ok(out.into());
    }

    println!("Downloading {url}");
    let downloading = || Message::Downloading { url: url.into() };
    let res = reqwest::get(url)
        .await
        .and_then(|res| res.error_for_status())
        .with_context(downloading)?;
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
