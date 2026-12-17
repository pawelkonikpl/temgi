//! Board access from Keycloak groups and the admin panel API
//! (`.github/task/board-access.md`, criteria A1-A16). Ala is an admin in `/developers`,
//! Bartek is in `/developers`, Celina in `/design` (see `common::fake_idp`).

mod common;

use common::TestApp;
use common::mcp::McpClient;
use reqwest::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

/// A `design` board only the `/design` group may open, with one task; returns the task key.
async fn design_board(app: &TestApp) -> String {
    let created = app
        .post(
            "/admin/boards",
            json!({"slug": "design", "name": "Design",
                "columns": [{"key": "todo", "name": "To Do"}],
                "access": "restricted",
                "rules": [{"kind": "group", "value": "/design"}]}),
        )
        .await;
    assert_eq!(created.status, StatusCode::CREATED, "{}", created.body);
    app.task("design", "Logo").await
}

fn slugs(reply: &Value) -> Vec<String> {
    reply
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["slug"].as_str().unwrap().to_string())
        .collect()
}

#[sqlx::test]
async fn existing_boards_stay_open_to_everyone(pool: PgPool) {
    let app = common::spawn(pool).await;
    let bartek = app.as_user(Some("bartek"));
    assert_eq!(slugs(&bartek.get("/boards").await.body), ["default"]);
    let admin = app.get("/admin/boards").await;
    assert_eq!(admin.body[0]["access"], "everyone");
    assert_eq!(admin.body[0]["rules"], json!([]));
}

#[sqlx::test]
async fn me_says_who_is_an_admin(pool: PgPool) {
    let app = common::spawn(pool).await;
    assert_eq!(app.get("/auth/me").await.body["is_admin"], true);
    let bartek = app.as_user(Some("bartek")).get("/auth/me").await;
    assert_eq!(bartek.body["is_admin"], false);
    assert!(bartek.body.get("groups").is_none(), "{}", bartek.body);
}

#[sqlx::test]
async fn a_group_rule_opens_the_board_to_its_members_only(pool: PgPool) {
    let app = common::spawn(pool).await;
    let key = design_board(&app).await;
    let celina = app.as_user(Some("celina"));
    let bartek = app.as_user(Some("bartek"));
    assert_eq!(
        slugs(&celina.get("/boards").await.body),
        ["default", "design"]
    );
    assert_eq!(slugs(&bartek.get("/boards").await.body), ["default"]);
    assert_eq!(
        celina.get(&format!("/tasks/{key}")).await.status,
        StatusCode::OK
    );
    assert!(app.get("/boards").await.body.to_string().contains("design"));
    assert!(
        celina.get("/boards").await.body[1].get("rules").is_none(),
        "access rules are for the admin API only"
    );
}

#[sqlx::test]
async fn outsiders_get_404_for_the_board_and_everything_on_it(pool: PgPool) {
    let app = common::spawn(pool).await;
    let key = design_board(&app).await;
    let sprint = app
        .post(
            "/boards/design/sprints",
            json!({"name": "S1", "start_date": "2026-01-05", "end_date": "2026-01-16"}),
        )
        .await;
    assert_eq!(sprint.status, StatusCode::CREATED, "{}", sprint.body);
    let sprint_id = sprint.body["id"].as_str().unwrap();
    let message = app.message("general", "Logo ideas", None).await;
    let bartek = app.as_user(Some("bartek"));
    let refused = [
        bartek.get("/boards/design").await,
        bartek.get(&format!("/tasks/{key}")).await,
        bartek.get(&format!("/tasks/{key}/context")).await,
        bartek.get(&format!("/tasks/{key}/criteria")).await,
        bartek.get(&format!("/tasks/{key}/comments")).await,
        bartek
            .post(&format!("/tasks/{key}/comments"), json!({"body": "hi"}))
            .await,
        bartek
            .patch(&format!("/tasks/{key}"), json!({"title": "x"}))
            .await,
        bartek
            .post("/tasks", json!({"board": "design", "title": "x"}))
            .await,
        bartek.get("/boards/design/sprints").await,
        bartek
            .post(
                &format!("/tasks/{key}/pins"),
                json!({"message_id": message}),
            )
            .await,
        bartek
            .post(
                &format!("/tasks/{key}/transcripts"),
                json!({"transcript_id": "00000000-0000-0000-0000-000000000000"}),
            )
            .await,
        bartek.get(&format!("/sprints/{sprint_id}")).await,
        bartek
            .put(
                "/boards/design/columns",
                json!([{"key": "todo", "name": "T"}]),
            )
            .await,
    ];
    for reply in refused {
        assert_eq!(reply.status, StatusCode::NOT_FOUND, "{}", reply.body);
    }
    let listed = bartek.get("/sprints").await;
    assert!(!listed.body.to_string().contains(sprint_id));
}

#[sqlx::test]
async fn task_lists_leave_out_boards_the_user_may_not_open(pool: PgPool) {
    let app = common::spawn(pool).await;
    let key = design_board(&app).await;
    app.task("default", "Open task").await;
    let bartek = app.as_user(Some("bartek")).get("/tasks").await;
    assert_eq!(bartek.body.as_array().unwrap().len(), 1);
    assert!(!bartek.body.to_string().contains(&key));
    let celina = app.as_user(Some("celina")).get("/tasks").await;
    assert_eq!(celina.body.as_array().unwrap().len(), 2);
}

#[sqlx::test]
async fn a_user_rule_works_at_once_without_a_new_login(pool: PgPool) {
    let app = common::spawn(pool).await;
    design_board(&app).await;
    let bartek = app.as_user(Some("bartek"));
    assert_eq!(
        bartek.get("/boards/design").await.status,
        StatusCode::NOT_FOUND
    );
    let patch = json!({"rules": [{"kind": "group", "value": "/design"},
        {"kind": "user", "value": "bartek-id", "label": "bartek"}]});
    let updated = app.patch("/admin/boards/design", patch).await;
    assert_eq!(updated.status, StatusCode::OK, "{}", updated.body);
    assert_eq!(updated.body["rules"][1]["label"], "bartek");
    assert_eq!(bartek.get("/boards/design").await.status, StatusCode::OK);
}

#[sqlx::test]
async fn only_admins_manage_boards(pool: PgPool) {
    let app = common::spawn(pool).await;
    let bartek = app.as_user(Some("bartek"));
    let refused = [
        bartek
            .post(
                "/boards",
                json!({"slug": "x", "name": "X",
                "columns": [{"key": "todo", "name": "To Do"}]}),
            )
            .await,
        bartek
            .patch("/boards/default", json!({"name": "Mine"}))
            .await,
        bartek.get("/admin/boards").await,
        bartek
            .patch("/admin/boards/default", json!({"access": "restricted"}))
            .await,
        bartek.get("/admin/directory/groups").await,
        bartek.get("/admin/directory/users?q=a").await,
    ];
    for reply in refused {
        assert_eq!(reply.status, StatusCode::FORBIDDEN, "{}", reply.body);
    }
    let renamed = app.patch("/boards/default", json!({"name": "Main"})).await;
    assert_eq!(renamed.status, StatusCode::OK);
}

#[sqlx::test]
async fn members_still_configure_columns(pool: PgPool) {
    let app = common::spawn(pool).await;
    let bartek = app.as_user(Some("bartek"));
    let columns = json!([{"key": "todo", "name": "To Do"}, {"key": "in_progress", "name": "Doing"},
        {"key": "done", "name": "Done"}]);
    let reply = bartek.put("/boards/default/columns", columns).await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
}

#[sqlx::test]
async fn a_restricted_board_without_rules_is_admin_only(pool: PgPool) {
    let app = common::spawn(pool).await;
    let patch = json!({"access": "restricted", "rules": []});
    assert_eq!(
        app.patch("/admin/boards/default", patch).await.status,
        StatusCode::OK
    );
    for user in ["bartek", "celina"] {
        let reply = app.as_user(Some(user)).get("/boards").await;
        assert_eq!(reply.body, json!([]), "{user}");
    }
    assert_eq!(slugs(&app.get("/boards").await.body), ["default"]);
}

#[sqlx::test]
async fn group_paths_match_exactly(pool: PgPool) {
    let app = common::spawn(pool).await;
    let patch = json!({"access": "restricted", "rules": [{"kind": "group", "value": "/Design"}]});
    app.patch("/admin/boards/default", patch).await;
    let celina = app.as_user(Some("celina"));
    assert_eq!(
        celina.get("/boards/default").await.status,
        StatusCode::NOT_FOUND
    );
}

#[sqlx::test]
async fn mcp_tools_follow_the_same_rules(pool: PgPool) {
    let app = common::spawn(pool).await;
    let key = design_board(&app).await;
    let bartek = app.as_user(Some("bartek"));
    let mut mcp = McpClient::connect(&bartek).await;
    let (_, boards) = mcp.tool("list_boards", json!({})).await;
    assert!(!boards.contains("design"), "{boards}");
    let (_, tasks) = mcp.tool("list_tasks", json!({})).await;
    assert!(!tasks.contains(&key), "{tasks}");
    let (err, ctx) = mcp.tool("get_task_context", json!({"task_key": key})).await;
    assert!(err, "{ctx}");
    assert!(ctx.contains("not found"), "{ctx}");
    let (err, sprints) = mcp.tool("list_sprints", json!({"board": "design"})).await;
    assert!(err, "{sprints}");
    let celina_app = app.as_user(Some("celina"));
    let mut celina = McpClient::connect(&celina_app).await;
    let (err, ctx) = celina
        .tool("get_task_context", json!({"task_key": key}))
        .await;
    assert!(!err, "{ctx}");
}

#[sqlx::test]
async fn the_directory_lists_groups_and_users(pool: PgPool) {
    let app = common::spawn(pool).await;
    let groups = app.get("/admin/directory/groups?q=dev").await;
    assert_eq!(groups.status, StatusCode::OK);
    assert_eq!(groups.body, json!([{"path": "/developers"}]));
    let users = app.get("/admin/directory/users?q=cel").await;
    assert_eq!(users.body[0]["id"], "celina-id");
    assert_eq!(users.body[0]["name"], "Celina Kowalska");
}

#[sqlx::test]
async fn invalid_access_settings_are_rejected(pool: PgPool) {
    let app = common::spawn(pool).await;
    let many: Vec<Value> = (0..=100)
        .map(|i| json!({"kind": "user", "value": format!("id-{i}")}))
        .collect();
    let cases = [
        json!({"rules": [{"kind": "role", "value": "admin"}]}),
        json!({"rules": [{"kind": "group", "value": "  "}]}),
        json!({"rules": [{"kind": "group", "value": "design"}]}),
        json!({"rules": many}),
        json!({"access": "public"}),
    ];
    for body in cases {
        let reply = app.patch("/admin/boards/default", body.clone()).await;
        assert_eq!(
            reply.status,
            StatusCode::BAD_REQUEST,
            "{body}: {}",
            reply.body
        );
    }
    let unchanged = app.get("/admin/boards").await;
    assert_eq!(unchanged.body[0]["access"], "everyone");
}

#[sqlx::test]
async fn duplicate_rules_are_saved_once(pool: PgPool) {
    let app = common::spawn(pool).await;
    let rule = json!({"kind": "group", "value": "/design"});
    let reply = app
        .patch("/admin/boards/default", json!({"rules": [rule, rule]}))
        .await;
    assert_eq!(reply.status, StatusCode::OK, "{}", reply.body);
    assert_eq!(reply.body["rules"].as_array().unwrap().len(), 1);
}
