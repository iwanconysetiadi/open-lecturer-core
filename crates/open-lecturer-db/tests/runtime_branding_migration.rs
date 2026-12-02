use open_lecturer_db::{
    ISkillRepository, SqliteSkillRepository, UpsertSkillParams, init_database_memory, resolve_agent_binding,
};

#[tokio::test]
async fn cony_label_preserves_runtime_bindings_and_custom_names() {
    let db = init_database_memory().await.unwrap();
    sqlx::query("UPDATE agent_metadata SET name = 'Open Lecturer Agent' WHERE id = '632f31d2'")
        .execute(db.pool())
        .await
        .unwrap();
    let migration = include_str!("../migrations/047_cony_display_name.sql");
    for _ in 0..2 {
        sqlx::raw_sql(migration).execute(db.pool()).await.unwrap();
    }
    let name: String = sqlx::query_scalar("SELECT name FROM agent_metadata WHERE id = '632f31d2'")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(name, "Cony");
    let binding = resolve_agent_binding(db.pool(), "open-lecturer")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(binding.agent_id, "632f31d2");
    sqlx::query("UPDATE agent_metadata SET name = 'My engine' WHERE id = '632f31d2'")
        .execute(db.pool())
        .await
        .unwrap();
    sqlx::raw_sql(migration).execute(db.pool()).await.unwrap();
    let name: String = sqlx::query_scalar("SELECT name FROM agent_metadata WHERE id = '632f31d2'")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(name, "My engine");
}

#[tokio::test]
async fn retired_weixin_skill_is_hidden_without_removing_user_imports() {
    let db = init_database_memory().await.unwrap();
    let repo = SqliteSkillRepository::new(db.pool().clone());
    repo.upsert_global(UpsertSkillParams {
        name: "weixin-file-send",
        description: Some("Old builtin"),
        path: "/builtin/weixin-file-send",
        source: "builtin",
        enabled: true,
    })
    .await
    .unwrap();
    repo.upsert(UpsertSkillParams {
        name: "weixin-file-send",
        description: Some("User import"),
        path: "/user/weixin-file-send",
        source: "user",
        enabled: true,
    })
    .await
    .unwrap();
    let migration = include_str!("../migrations/046_retire_weixin_builtin_skill.sql");
    for _ in 0..2 {
        sqlx::raw_sql(migration).execute(db.pool()).await.unwrap();
    }
    let active_global: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM skills WHERE name = 'weixin-file-send' AND user_id IS NULL AND deleted_at IS NULL",
    )
    .fetch_one(db.pool())
    .await
    .unwrap();
    assert_eq!(active_global, 0);
    let user_skill = repo.find_by_name("weixin-file-send").await.unwrap().unwrap();
    assert_eq!(user_skill.source, "user");
}

#[tokio::test]
async fn runtime_icon_upgrade_uses_the_supplied_color_logo() {
    let db = init_database_memory().await.unwrap();
    sqlx::query("UPDATE agent_metadata SET icon = '/api/assets/logos/brand/open-lecturer.svg' WHERE id = '632f31d2'")
        .execute(db.pool())
        .await
        .unwrap();
    let migration = include_str!("../migrations/045_open_lecturer_brand_icon.sql");
    for _ in 0..2 {
        sqlx::raw_sql(migration).execute(db.pool()).await.unwrap();
    }
    let icon: String = sqlx::query_scalar("SELECT icon FROM agent_metadata WHERE id = '632f31d2'")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(icon, "/api/assets/logos/brand/open-lecturer.png");
    sqlx::query("UPDATE agent_metadata SET icon = '/custom-logo.png' WHERE id = '632f31d2'")
        .execute(db.pool())
        .await
        .unwrap();
    sqlx::raw_sql(migration).execute(db.pool()).await.unwrap();
    let icon: String = sqlx::query_scalar("SELECT icon FROM agent_metadata WHERE id = '632f31d2'")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(icon, "/custom-logo.png");
}

#[tokio::test]
async fn runtime_rename_preserves_identity_and_resolves_the_new_label() {
    let db = init_database_memory().await.unwrap();
    sqlx::query("UPDATE agent_metadata SET agent_type = 'aionrs', name = 'Aion CLI' WHERE id = '632f31d2'")
        .execute(db.pool())
        .await
        .unwrap();
    let migration = include_str!("../migrations/044_open_lecturer_runtime.sql");
    // Both an upgrade and a repeated application must preserve stable ids.
    for _ in 0..2 {
        sqlx::raw_sql(migration).execute(db.pool()).await.unwrap();
    }
    let binding = resolve_agent_binding(db.pool(), "open-lecturer")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(binding.agent_id, "632f31d2");
    assert_eq!(binding.agent_type, "open-lecturer");
    let name: String = sqlx::query_scalar("SELECT name FROM agent_metadata WHERE id = '632f31d2'")
        .fetch_one(db.pool())
        .await
        .unwrap();
    assert_eq!(name, "Open Lecturer Agent");
}
