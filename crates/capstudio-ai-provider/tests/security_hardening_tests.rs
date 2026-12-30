// SPDX-License-Identifier: Apache-2.0

use capstudio_ai_provider::http_client::HttpLlmClient;
use capstudio_ai_provider::{LocalOpenAiCompatibleProvider, LocalSecretRedactor};
use capstudio_api::{ChatMessage, ChatRole, LlmRequest, SecretRedactor};

#[test]
fn secret_redactor_scrubs_multi_param_query_and_url_userinfo() {
    let redactor = LocalSecretRedactor;
    let url_q = "https://api.example.com/v1?foo=bar&api_key=sk-secret999999&mode=fast";
    let redacted_q = redactor.redact(url_q);
    assert!(!redacted_q.contains("sk-secret999999"));
    assert!(redacted_q.contains("api_key=[REDACTED]"));
    assert!(redacted_q.contains("foo=bar"));

    let url_auth = "https://svc:sk-secret888888@api.example.com/v1/chat";
    let redacted_auth = redactor.redact(url_auth);
    assert!(!redacted_auth.contains("sk-secret888888"));
    assert!(redacted_auth.contains("svc:[REDACTED]@api.example.com"));
}

#[test]
fn http_client_rejects_crlf_in_api_key_before_network_io() {
    let client = HttpLlmClient::default();
    let provider = LocalOpenAiCompatibleProvider::new("http://127.0.0.1:11434/v1");
    let req = LlmRequest {
        model: "llama3".into(),
        messages: vec![ChatMessage {
            role: ChatRole::User,
            content: "hi".into(),
        }],
        max_tokens: 16,
    };
    let err = client
        .chat_completion(
            &provider,
            &req,
            Some("sk-valid
X-Injected: 1"),
            &LocalSecretRedactor,
        )
        .expect_err("CRLF api_key must be rejected");
    assert!(err.to_string().contains("control characters"));
}
