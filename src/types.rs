//! Response type for ThunderStore API.

use serde::{Deserialize, Serialize};

/// Response from a ThunderStore API request.
/// Body is the raw bytes (decompressed if the server sent gzip/brotli/deflate).
#[derive(Debug, Clone)]
pub struct ThunderStoreResponse {
    /// HTTP status code.
    pub status: u16,
    /// Raw response bytes.
    pub body: Vec<u8>,
    /// Content-Type header value, if present.
    pub content_type: Option<String>,
    /// Filename inferred from Content-Disposition, if present.
    pub file_name: Option<String>,
}

/// A single ZIP archive entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZipEntryInfo {
    /// Entry path inside the archive.
    pub path: String,
    /// True when this entry is a directory.
    pub is_dir: bool,
    /// Compressed size in bytes.
    pub compressed_size: u64,
    /// Uncompressed size in bytes.
    pub uncompressed_size: u64,
    /// Last modified timestamp in `YYYY-MM-DD HH:MM:SS` format, when available.
    pub modified: Option<String>,
}

/// ZIP archive inspection summary.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZipInspectionResult {
    /// True when bytes look like a ZIP file signature.
    pub is_zip: bool,
    /// True when archive parsing succeeded.
    pub valid_zip: bool,
    /// Number of entries discovered in the archive.
    pub entry_count: usize,
    /// Per-entry metadata.
    pub entries: Vec<ZipEntryInfo>,
    /// Parse/entry errors encountered during inspection.
    pub errors: Vec<String>,
}
