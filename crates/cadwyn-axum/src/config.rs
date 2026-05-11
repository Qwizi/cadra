//! Runtime configuration for [`crate::CadwynLayer`].

/// Tuning knobs for the cadwyn pipeline.
#[derive(Clone, Debug)]
pub struct CadwynConfig {
    /// Maximum number of bytes to buffer when migrating a body. Larger bodies (or streams)
    /// are passed through unchanged. Default: 1 MiB.
    pub max_buffer_bytes: usize,

    /// Whether to attempt body migration when `Content-Type` does not look like JSON.
    /// Default: false — non-JSON bodies are passed through.
    pub migrate_non_json: bool,
}

impl Default for CadwynConfig {
    fn default() -> Self {
        Self { max_buffer_bytes: 1024 * 1024, migrate_non_json: false }
    }
}
