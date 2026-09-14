use std::collections::HashMap;
use std::error::Error;

use bamlish::{B, ClientRegistry, TypeBuilder};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

type TestResult = Result<(), Box<dyn Error + Send + Sync>>;

async fn fake_client(
    content: Value,
    expected_request_fragments: &[&str],
) -> Result<(ClientRegistry, JoinHandle<()>), Box<dyn Error + Send + Sync>> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let expected_request_fragments = expected_request_fragments
        .iter()
        .map(|fragment| (*fragment).to_string())
        .collect::<Vec<_>>();
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.expect("accept fake LLM request");
        let request = read_http_request(&mut socket).await;
        for fragment in expected_request_fragments {
            assert!(
                request.contains(&fragment),
                "fake LLM request omitted expected fragment: {fragment}"
            );
        }

        let body = json!({
            "id": "chatcmpl-fake",
            "object": "chat.completion",
            "created": 0,
            "model": "fake",
            "choices": [{
                "index": 0,
                "message": {"role": "assistant", "content": content.to_string()},
                "finish_reason": "stop"
            }],
            "usage": {"prompt_tokens": 1, "completion_tokens": 1, "total_tokens": 2}
        })
        .to_string();
        let response = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        socket
            .write_all(response.as_bytes())
            .await
            .expect("write fake LLM response");
    });

    let mut registry = ClientRegistry::new();
    registry.add_llm_client(
        "FakeLLM",
        "openai-generic",
        HashMap::from([
            (
                "base_url".to_string(),
                json!(format!("http://{address}/v1")),
            ),
            ("api_key".to_string(), json!("fake")),
            ("model".to_string(), json!("fake")),
            ("default_role".to_string(), json!("user")),
        ]),
    );
    registry.set_primary_client("FakeLLM");
    Ok((registry, server))
}

async fn read_http_request(socket: &mut tokio::net::TcpStream) -> String {
    let mut request = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let read = socket
            .read(&mut chunk)
            .await
            .expect("read fake LLM request");
        if read == 0 {
            break;
        }
        request.extend_from_slice(&chunk[..read]);
        let Some(header_end) = request.windows(4).position(|window| window == b"\r\n\r\n") else {
            continue;
        };
        let headers = String::from_utf8_lossy(&request[..header_end]);
        let content_length = headers
            .lines()
            .find_map(|line| {
                let (name, value) = line.split_once(':')?;
                name.eq_ignore_ascii_case("content-length")
                    .then(|| value.trim().parse::<usize>().ok())
                    .flatten()
            })
            .unwrap_or_default();
        if request.len() >= header_end + 4 + content_length {
            break;
        }
    }
    String::from_utf8_lossy(&request).into_owned()
}

#[tokio::test]
async fn fake_client_supports_dynamic_evaluation_types() -> TestResult {
    let (registry, server) = fake_client(
        json!({
            "score": 0.9,
            "reasoning": "Correct and concise.",
            "dimensions": [{
                "dimension": "COMPLETENESS",
                "score": 0.8,
                "reasoning": "Covers the core mechanism."
            }],
            "reviewer_notes": "Deterministic fixture"
        }),
        &["Explain ownership.", "Each value has one owner."],
    )
    .await?;
    let types = TypeBuilder::new();
    types
        .EvaluationDimension()
        .inner()
        .add_value("COMPLETENESS")?;
    types
        .ModelResponseEvaluation()
        .inner()
        .add_property("reviewer_notes", &types.string())?;

    let result = B
        .EvaluateModelResponse
        .with_client_registry(&registry)
        .with_type_builder(&types)
        .call("Explain ownership.", "Each value has one owner.")
        .await?;
    server.await?;

    assert_eq!(result.score, 0.9);
    assert_eq!(
        result.get::<String>("reviewer_notes")?,
        "Deterministic fixture"
    );
    Ok(())
}

#[tokio::test]
async fn fake_client_supports_dynamic_planning_types() -> TestResult {
    let (registry, server) = fake_client(
        json!({
            "agents": [{
                "name": "research",
                "role": "Inspect upstream behavior.",
                "prompt": "Research the API and report evidence.",
                "tools": ["WEB_FETCH"],
                "preferred_model": "local"
            }]
        }),
        &["Research an API.", "Rust workspace", "Read-only agents"],
    )
    .await?;
    let types = TypeBuilder::new();
    types.ParallelAgentTool().inner().add_value("WEB_FETCH")?;
    types
        .ParallelAgentSpec()
        .inner()
        .add_property("preferred_model", &types.string())?;

    let result = B
        .DesignParallelAgents
        .with_client_registry(&registry)
        .with_type_builder(&types)
        .call("Research an API.", "Rust workspace", "Read-only agents")
        .await?;
    server.await?;

    assert_eq!(
        result.agents[0].instructions,
        "Research the API and report evidence."
    );
    assert_eq!(result.agents[0].get::<String>("preferred_model")?, "local");
    Ok(())
}

#[tokio::test]
async fn fake_client_supports_dynamic_retrieval_types() -> TestResult {
    let (registry, server) = fake_client(
        json!({
            "answer": "The migration completed on Friday.",
            "supported_by_context": true,
            "citations": [{
                "kind": "DATABASE_RECORD",
                "source": "release-42",
                "excerpt": "completed Friday"
            }],
            "confidence": 0.95
        }),
        &["[release-42] completed Friday", "When did it complete?"],
    )
    .await?;
    let types = TypeBuilder::new();
    types.CitationKind().inner().add_value("DATABASE_RECORD")?;
    types
        .GroundedAnswer()
        .inner()
        .add_property("confidence", &types.float())?;

    let result = B
        .AnswerFromDocuments
        .with_client_registry(&registry)
        .with_type_builder(&types)
        .call("[release-42] completed Friday", "When did it complete?")
        .await?;
    server.await?;

    assert!(result.supported_by_context);
    assert_eq!(result.get::<f64>("confidence")?, 0.95);
    Ok(())
}

#[tokio::test]
async fn fake_client_supports_dynamic_git_authoring_types() -> TestResult {
    let (registry, server) = fake_client(
        json!({
            "commit_type": "DEPENDENCIES",
            "scope": "baml",
            "description": "update generated client dependencies",
            "body": null,
            "breaking_change": false
        }),
        &["feature/extensions", "+dependency", "M Cargo.toml"],
    )
    .await?;
    let types = TypeBuilder::new();
    types.CommitType().inner().add_value("DEPENDENCIES")?;
    types
        .CommitMessage()
        .inner()
        .add_property("breaking_change", &types.bool())?;
    let context = bamlish::GitCommitContext {
        branch: "feature/extensions".into(),
        staged_diff: "+dependency".into(),
        staged_stat: "Cargo.toml | 1 +".into(),
        unstaged_stat: None,
        recent_log: "chore(deps): update runtime".into(),
        status: "M Cargo.toml".into(),
    };

    let result = B
        .GenerateCommitMessage
        .with_client_registry(&registry)
        .with_type_builder(&types)
        .call(&context)
        .await?;
    server.await?;

    assert_eq!(result.description, "update generated client dependencies");
    assert!(!result.get::<bool>("breaking_change")?);
    Ok(())
}

#[tokio::test]
async fn fake_client_supports_dynamic_conflict_types() -> TestResult {
    let (registry, server) = fake_client(
        json!({
            "resolved": [{
                "path": "generated.rs",
                "content": "regenerated content",
                "confidence": 0.99,
                "strategy": "GENERATED_REBUILD",
                "rationale": "Regeneration is authoritative.",
                "warnings": []
            }],
            "needs_human": []
        }),
        &["generated.rs", "old", "new"],
    )
    .await?;
    let types = TypeBuilder::new();
    types
        .MergeResolutionStrategy()
        .inner()
        .add_value("GENERATED_REBUILD")?;
    let warnings = types.list(&types.string());
    types
        .ResolvedMergeConflict()
        .inner()
        .add_property("warnings", &warnings)?;
    let files = vec![bamlish::MergeConflictInput {
        path: "generated.rs".into(),
        ours: "old".into(),
        theirs: "new".into(),
        base: Some("base".into()),
    }];

    let result = B
        .ResolveMergeConflicts
        .with_client_registry(&registry)
        .with_type_builder(&types)
        .call(&files)
        .await?;
    server.await?;

    assert_eq!(result.resolved[0].content, "regenerated content");
    assert!(result.resolved[0].has("warnings"));
    Ok(())
}

#[tokio::test]
async fn fake_client_supports_dynamic_operations_types() -> TestResult {
    let (registry, server) = fake_client(
        json!({
            "timestamp": "2026-09-13T06:00:00Z",
            "service": "api",
            "level": "ERROR",
            "severity": "ERROR",
            "category": "KUBERNETES",
            "summary": "Pod is crash looping.",
            "root_cause": "Invalid deployment configuration.",
            "is_actionable": true,
            "suggested_next_steps": ["Inspect the previous container logs."],
            "entities": [{"kind": "pod", "value": "api-123"}],
            "confidence": 0.9,
            "namespace": "payments"
        }),
        &["ERROR api pod CrashLoopBackOff in namespace payments"],
    )
    .await?;
    let types = TypeBuilder::new();
    types.OperationsCategory().inner().add_value("KUBERNETES")?;
    types
        .ProductionLogEvent()
        .inner()
        .add_property("namespace", &types.string())?;

    let result = B
        .AnalyzeProductionLog
        .with_client_registry(&registry)
        .with_type_builder(&types)
        .call("ERROR api pod CrashLoopBackOff in namespace payments")
        .await?;
    server.await?;

    assert_eq!(result.summary, "Pod is crash looping.");
    assert_eq!(result.get::<String>("namespace")?, "payments");
    Ok(())
}
