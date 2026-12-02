use open_lecturer_db::{IAgentMetadataRepository, SqliteAgentMetadataRepository, init_database_memory};

/// Migration 038: the builtin lecturer agent (Open Lecturer Agent, seed id `632f31d2`)
/// carries a constructed at-turn fork capability — the same shape 036 wrote
/// for codex (turn anchors are stamped by the lecturer manager + engine).
#[tokio::test]
async fn lecturer_builtin_agent_declares_at_turn_fork_capability() {
    let db = init_database_memory().await.unwrap();
    let repo = SqliteAgentMetadataRepository::new(db.pool().clone());

    let lecturer = repo
        .get("632f31d2")
        .await
        .unwrap()
        .expect("seeded Open Lecturer Agent row");
    assert_eq!(lecturer.agent_type, "open-lecturer");
    assert_eq!(lecturer.backend, None, "lecturer resolves by agent_type, not backend");

    let capabilities: serde_json::Value = serde_json::from_str(
        lecturer
            .agent_capabilities
            .as_deref()
            .expect("constructed capabilities"),
    )
    .unwrap();
    assert_eq!(
        capabilities["session_capabilities"]["fork"],
        serde_json::json!({"at_turn": true}),
        "at-turn fork: anchors are stamped on lecturer rows and session messages"
    );
}
