use thiserror::Error;

#[derive(Error, Debug)]
pub enum ExtractionError {
    #[error("Failed to parse JSON: {0}")]
    ParseError(#[from] serde_json::Error),
    #[error("No valid JSON structure found in the LLM output")]
    NoJsonFound,
    #[error("Dirty regex fallback extraction failed: {0}")]
    RegexFallbackFailed(String),
}
