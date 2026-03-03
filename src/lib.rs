//! ThunderStore REST API client.

mod error;
mod types;

use std::io::Cursor;

pub use error::ThunderStoreError;
pub use types::{ThunderStoreResponse, ZipEntryInfo, ZipInspectionResult};

const BASE_URL: &str = "https://thunderstore.io";

fn parse_method(method: &str) -> Result<reqwest::Method, ThunderStoreError> {
    method
        .parse()
        .map_err(|_| ThunderStoreError::InvalidInput("invalid method".into()))
}

fn with_query(mut url: url::Url, query: Option<&[(String, String)]>) -> url::Url {
    if let Some(q) = query {
        for (k, v) in q.iter().filter(|(_, v)| !v.is_empty()) {
            url.query_pairs_mut().append_pair(k, v);
        }
    }
    url
}

fn parse_file_name(content_disposition: Option<&str>) -> Option<String> {
    content_disposition.and_then(|s| {
        s.split(';').find_map(|part| {
            let trimmed = part.trim();
            trimmed
                .strip_prefix("filename=")
                .map(|value| value.trim_matches('"').to_string())
        })
    })
}

async fn do_request(
    method: &str,
    url: url::Url,
    body: Option<&[u8]>,
) -> Result<ThunderStoreResponse, ThunderStoreError> {
    let mut request = reqwest::Client::builder()
        .gzip(true)
        .brotli(true)
        .deflate(true)
        .build()
        .map_err(|e| ThunderStoreError::Client(e.to_string()))?
        .request(parse_method(method)?, url);

    request = request.header("Accept", "application/json, application/octet-stream, */*");
    request = request.header("User-Agent", "NexusMods-API-Tester/1.0 (+https://github.com)");

    if let Some(b) = body {
        if !b.is_empty() {
            request = request.body(b.to_vec());
            request = request.header("Content-Type", "application/json");
        }
    }

    let response = request
        .send()
        .await
        .map_err(|e| ThunderStoreError::Network(e.to_string()))?;

    let status = response.status().as_u16();
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let file_name = parse_file_name(
        response
            .headers()
            .get(reqwest::header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok()),
    );
    let bytes = response
        .bytes()
        .await
        .map_err(|e| ThunderStoreError::Network(e.to_string()))?;

    Ok(ThunderStoreResponse {
        status,
        body: bytes.to_vec(),
        content_type,
        file_name,
    })
}

/// Perform an HTTP request to the ThunderStore API.
/// Path should start with `/` (e.g. `/api/v1/package/`).
/// Query params are appended to the URL; body is sent as raw bytes (e.g. JSON string).
pub async fn request(
    method: &str,
    path: &str,
    query: Option<&[(String, String)]>,
    body: Option<&[u8]>,
) -> Result<ThunderStoreResponse, ThunderStoreError> {
    let path = path.trim_start_matches('/');
    let base = BASE_URL.trim_end_matches('/');
    let url_string = format!("{}/{}", base, path);
    let url = url::Url::parse(&url_string).map_err(|e| ThunderStoreError::InvalidInput(e.to_string()))?;
    do_request(method, with_query(url, query), body).await
}

/// Perform an HTTP request to an absolute URL.
/// Useful for binary download URLs returned by ThunderStore endpoints.
pub async fn request_url(
    method: &str,
    absolute_url: &str,
    query: Option<&[(String, String)]>,
    body: Option<&[u8]>,
) -> Result<ThunderStoreResponse, ThunderStoreError> {
    let parsed = url::Url::parse(absolute_url)
        .map_err(|e| ThunderStoreError::InvalidInput(format!("invalid absolute URL: {}", e)))?;
    if parsed.scheme() != "https" {
        return Err(ThunderStoreError::InvalidInput(
            "absolute URL must use https".into(),
        ));
    }
    do_request(method, with_query(parsed, query), body).await
}

/// Inspect ZIP bytes and return archive metadata (no extraction).
pub fn inspect_zip_bytes(bytes: &[u8]) -> ZipInspectionResult {
    let mut out = ZipInspectionResult::default();
    out.is_zip = bytes.starts_with(&[0x50, 0x4b, 0x03, 0x04])
        || bytes.starts_with(&[0x50, 0x4b, 0x05, 0x06])
        || bytes.starts_with(&[0x50, 0x4b, 0x07, 0x08]);

    let reader = Cursor::new(bytes);
    let mut archive = match zip::ZipArchive::new(reader) {
        Ok(archive) => archive,
        Err(e) => {
            out.valid_zip = false;
            out.errors.push(format!("zip parse error: {}", e));
            return out;
        }
    };

    out.valid_zip = true;
    out.entry_count = archive.len();

    for i in 0..archive.len() {
        match archive.by_index(i) {
            Ok(file) => {
                let dt = file.last_modified();
                let modified = Some(format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                    dt.year(),
                    dt.month(),
                    dt.day(),
                    dt.hour(),
                    dt.minute(),
                    dt.second()
                ));
                out.entries.push(ZipEntryInfo {
                    path: file.name().to_string(),
                    is_dir: file.is_dir(),
                    compressed_size: file.compressed_size(),
                    uncompressed_size: file.size(),
                    modified,
                });
            }
            Err(e) => out.errors.push(format!("zip entry {} error: {}", i, e)),
        }
    }

    out
}
