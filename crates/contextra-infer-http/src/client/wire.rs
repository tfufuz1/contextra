use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub(super) struct ChatRequest {
    pub(super) model: String,
    pub(super) messages: Vec<ChatMessage>,
    pub(super) stream: bool,
}

#[derive(Serialize, Clone, Debug)]
pub(super) struct ChatMessage {
    pub(super) role: String,
    pub(super) content: String,
}

#[derive(Deserialize)]
pub(super) struct ChatStreamChunk {
    pub(super) message: Option<ChatMessageResponse>,
    #[serde(default)]
    pub(super) done: bool,
    /// Ollama meldet Fehler während der Erzeugung als Zeile trotz HTTP 200.
    pub(super) error: Option<serde::de::IgnoredAny>,
}

#[derive(Deserialize)]
pub(super) struct ChatMessageResponse {
    pub(super) content: String,
}

#[derive(Serialize)]
pub(super) struct GenerateRequest<'a> {
    pub(super) model: &'a str,
    pub(super) prompt: &'a str,
    pub(super) stream: bool,
}

#[derive(Deserialize)]
pub(super) struct GenerateResponse {
    pub(super) response: String,
}

#[derive(Serialize)]
pub(super) struct EmbedRequest<'a> {
    pub(super) model: &'a str,
    pub(super) prompt: &'a str,
}

#[derive(Deserialize)]
pub(super) struct EmbedResponse {
    pub(super) embedding: Vec<f32>,
}

/// Batch-Embedding Request für `/api/embed` (Ollama ≥ 0.3.9).
#[derive(Serialize)]
pub(super) struct BatchEmbedRequest<'a> {
    pub(super) model: &'a str,
    pub(super) input: Vec<&'a str>,
}

/// Batch-Embedding Response.
#[derive(Deserialize)]
pub(super) struct BatchEmbedResponse {
    pub(super) embeddings: Vec<Vec<f32>>,
}

/// Antwort von `/v1/embeddings` (OpenAI-kompatibel).
#[derive(Deserialize)]
pub(super) struct OpenAiEmbedResponse {
    pub(super) data: Vec<OpenAiEmbedding>,
}

#[derive(Deserialize)]
pub(super) struct OpenAiEmbedding {
    pub(super) index: usize,
    pub(super) embedding: Vec<f32>,
}

/// Liest JSON vom Server. Der Fehler nennt nur die Art: Der Text von `serde_json` würde
/// Teile der Antwort wiederholen.
pub(crate) fn parse_json<T: serde::de::DeserializeOwned>(
    bytes: &[u8],
) -> std::result::Result<T, &'static str> {
    use serde_json::error::Category;
    serde_json::from_slice(bytes).map_err(|e| match e.classify() {
        Category::Io => "unreadable JSON",
        Category::Syntax => "malformed JSON",
        Category::Data => "unexpected JSON structure",
        Category::Eof => "truncated JSON",
    })
}
