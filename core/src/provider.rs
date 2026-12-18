//! Which AI provider runs a model, by the model's name. Calling one is the host's job (src/driver.rs `Host`).

pub fn provider_of(model: &str) -> &'static str {
    if model.starts_with("openai/gpt-oss") {
        // Groq's name for them; checked before "gpt", which is OpenAI's
        "groq"
    } else if model.starts_with("claude") {
        "anthropic"
    } else if model.starts_with("gpt") || model.starts_with("o1") || model.starts_with("o3") {
        "openai"
    } else if model.starts_with("gemini") {
        "google"
    } else if model.starts_with("deepseek") {
        "deepseek"
    } else {
        "ollama"
    }
}
