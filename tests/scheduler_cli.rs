//! End-to-end tests with a loopback-only mock Ollama, synthetic text and real SQLite.
//! No paid API call, PDFium, OS credential store or user document required.
use ai_book_translator::{Book, WORKER_TTL};
use axum::{http::StatusCode, response::IntoResponse, routing::post, Json, Router};
use serde_json::{json, Value};
use std::{
    path::Path,
    process::{Command, Output},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
};
use task_scheduler::{Gate, Queue, Receipt, Spec};
fn checkpoint(root: &Path, key: &str, hash_char: &str) -> Book {
    let p = root.join(key);
    std::fs::create_dir(&p).unwrap();
    std::fs::write(
        p.join("config.json"),
        json!({"book_id":hash_char.repeat(64),"glossary":""}).to_string(),
    )
    .unwrap();
    let db = rusqlite::Connection::open(p.join("state.sqlite")).unwrap();
    db.execute_batch("CREATE TABLE blocks(id INTEGER PRIMARY KEY,page INTEGER,kind TEXT,source TEXT,translation TEXT); INSERT INTO blocks VALUES(0,0,'text','Hello',NULL),(1,0,'text','World',NULL);").unwrap();
    Book::open(&p).unwrap()
}
async fn mock(rate_limited: bool) -> (String, Arc<AtomicUsize>, tokio::task::JoinHandle<()>) {
    let count = Arc::new(AtomicUsize::new(0));
    let c = count.clone();
    let app=Router::new().route("/api/chat",post(move||{let c=c.clone();async move{c.fetch_add(1,Ordering::SeqCst);if rate_limited {(StatusCode::TOO_MANY_REQUESTS,[("retry-after","1")],"rate limited").into_response()}else{Json(json!({"done":true,"done_reason":"stop","message":{"content":"Xin chao"},"prompt_eval_count":12,"eval_count":4})).into_response()}}}));
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", l.local_addr().unwrap());
    let h = tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
    (url, count, h)
}
async fn cli(root: &Path, args: &[&str]) -> Output {
    let w = root.join("book");
    let args = args.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    tokio::task::spawn_blocking(move || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_ai-book-translator"));
        security_core::strip_secrets(&mut cmd);
        cmd.arg("--work")
            .arg(w)
            .arg("jobs")
            .args(args)
            .output()
            .unwrap()
    })
    .await
    .unwrap()
}
fn read(out: Output) -> Value {
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout).unwrap()
}
#[tokio::test]
async fn batch_persists_and_budget_limits_each_book() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let a = checkpoint(root, "a", "a");
    let b = checkpoint(root, "b", "b");
    let (url, count, server) = mock(false).await;
    let ids = read(
        cli(
            root,
            &[
                "enqueue",
                "--book",
                "a",
                "--book",
                "b",
                "--engine",
                "ollama",
                "--model",
                "test",
                "--local-url",
                &url,
                "--max-chunks",
                "1",
                "--max-requests",
                "1",
            ],
        )
        .await,
    );
    assert_eq!(ids["enqueued"].as_array().unwrap().len(), 2);
    read(
        cli(
            root,
            &[
                "run",
                "--engine",
                "ollama",
                "--model",
                "test",
                "--local-url",
                &url,
            ],
        )
        .await,
    );
    let list = read(cli(root, &["list"]).await);
    assert_eq!(count.load(Ordering::SeqCst), 2);
    for j in list["jobs"].as_array().unwrap() {
        assert_eq!(j["state"], "limited");
        assert_eq!(j["requests_started"], 1);
        assert_eq!(j["chunks_started"], 1);
        assert!(j.get("lease_token").is_none());
        assert_eq!(j["usage"]["reported_responses"], 1);
        assert_eq!(j["usage"]["input_tokens"], 12);
        assert_eq!(j["usage"]["output_tokens"], 4);
    }
    assert_eq!(a.progress().unwrap()["completed"], 1);
    assert_eq!(b.progress().unwrap()["completed"], 1);
    read(cli(root, &["run"]).await);
    assert_eq!(count.load(Ordering::SeqCst), 2);
    server.abort();
}
#[tokio::test]
async fn retry_cannot_exceed_http_budget() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let b = checkpoint(root, "a", "a");
    let (url, count, server) = mock(true).await;
    read(
        cli(
            root,
            &[
                "enqueue",
                "--book",
                "a",
                "--engine",
                "ollama",
                "--model",
                "test",
                "--local-url",
                &url,
                "--max-requests",
                "1",
            ],
        )
        .await,
    );
    read(cli(root, &["run"]).await);
    let jobs = read(cli(root, &["list"]).await);
    assert_eq!(jobs["jobs"][0]["state"], "limited");
    assert_eq!(jobs["jobs"][0]["requests_started"], 1);
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_eq!(b.progress().unwrap()["completed"], 0);
    assert_eq!(b.reserve(1, WORKER_TTL).unwrap()["chunks"][0]["id"], 0);
    server.abort();
}
#[tokio::test]
async fn restart_releases_only_recorded_lease_and_preserves_budget() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let b = checkpoint(root, "a", "a");
    let q = Queue::open(root).unwrap();
    let s = Spec {
        engine: "ollama".into(),
        model: "test".into(),
        local_url: "http://127.0.0.1:11434".into(),
        cloud_consent: false,
        remote_consent: false,
        max_chunks: Some(1),
        max_requests: Some(1),
    };
    let id = q.enqueue(&["a".into()], &s).unwrap()[0];
    {
        let r = q.runner().unwrap();
        assert_eq!(r.claim(None, false, false).unwrap().unwrap().id, id);
        let v = b.reserve(1, WORKER_TTL).unwrap();
        let chunk = &v["chunks"][0];
        let receipt = Receipt {
            chunk_id: chunk["id"].as_i64().unwrap(),
            lease_token: chunk["lease_token"].as_str().unwrap().to_string(),
        };
        assert_eq!(r.record(id, &receipt).unwrap(), Gate::Proceed);
        assert_eq!(r.charge_request(id).unwrap(), Gate::Proceed);
    }
    let other = b.reserve(1, WORKER_TTL).unwrap();
    assert_eq!(other["chunks"][0]["id"], 1);
    // No HTTP call expected: budget exhausted before scheduler process restarts.
    read(cli(root, &["run"]).await);
    let j = q.get(id).unwrap();
    assert_eq!(j.state, "limited");
    assert_eq!(j.requests_started, 1);
    let recovered = b.reserve(2, WORKER_TTL).unwrap();
    let chunks = recovered["chunks"].as_array().unwrap();
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0]["id"], 0);
}

#[tokio::test]
async fn memory_hit_does_not_charge_http_attempt() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let b = checkpoint(root, "a", "a");
    let db = rusqlite::Connection::open(b.root().join("state.sqlite")).unwrap();
    db.execute_batch("UPDATE blocks SET source='Hello' WHERE id=1; INSERT INTO blocks VALUES(2,0,'text','Remaining',NULL);").unwrap();
    drop(db);
    b.configure_quality(Some(true), None, None, None, None)
        .unwrap();
    let (url, count, server) = mock(false).await;
    read(
        cli(
            root,
            &[
                "enqueue",
                "--book",
                "a",
                "--engine",
                "ollama",
                "--model",
                "test",
                "--local-url",
                &url,
                "--max-chunks",
                "2",
                "--max-requests",
                "2",
            ],
        )
        .await,
    );
    read(cli(root, &["run"]).await);
    let jobs = read(cli(root, &["list"]).await);
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_eq!(jobs["jobs"][0]["requests_started"], 1);
    assert_eq!(jobs["jobs"][0]["chunks_started"], 2);
    assert_eq!(jobs["jobs"][0]["usage"]["reported_responses"], 1);
    assert_eq!(b.quality_report(100).unwrap()["memory_hits"], 1);
    assert_eq!(b.progress().unwrap()["remaining"], 1);
    server.abort();
}

#[tokio::test]
async fn kill_during_http_preserves_budget_and_unrelated_lease() {
    use std::{
        process::{Child, Stdio},
        time::Duration,
    };

    // Always stop and reap the child even if a test assertion panics.
    struct ChildGuard(Child);
    impl Drop for ChildGuard {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let b = checkpoint(root, "a", "a");
    let q = Queue::open(root).unwrap();
    let entered = Arc::new(tokio::sync::Notify::new());
    let calls = Arc::new(AtomicUsize::new(0));
    let app = Router::new().route(
        "/api/chat",
        post({
            let entered = entered.clone();
            let calls = calls.clone();
            move || {
                let entered = entered.clone();
                let calls = calls.clone();
                async move {
                    calls.fetch_add(1, Ordering::SeqCst);
                    entered.notify_one();
                    std::future::pending::<StatusCode>().await
                }
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let id = q
        .enqueue(
            &["a".into()],
            &Spec {
                engine: "ollama".into(),
                model: "test".into(),
                local_url: url.clone(),
                cloud_consent: false,
                remote_consent: false,
                max_chunks: Some(2),
                max_requests: Some(1),
            },
        )
        .unwrap()[0];

    let mut command = Command::new(env!("CARGO_BIN_EXE_ai-book-translator"));
    security_core::strip_secrets(&mut command);
    let mut child = ChildGuard(
        command
            .arg("--work")
            .arg(root.join("book"))
            .args([
                "jobs",
                "run",
                "--engine",
                "ollama",
                "--model",
                "test",
                "--local-url",
                &url,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );

    // Arrival at the loopback server proves the request was sent. The server
    // deliberately withholds its response, so no translation can be saved.
    tokio::time::timeout(Duration::from_secs(30), entered.notified())
        .await
        .expect("scheduler did not send mock request before timeout");
    assert!(child.0.try_wait().unwrap().is_none());
    assert!(q.runner().is_err());
    let running = q.get(id).unwrap();
    assert_eq!(running.state, "running");
    assert_eq!(running.chunks_started, 1);
    assert_eq!(running.requests_started, 1);
    assert_eq!(b.progress().unwrap()["completed"], 0);

    let unrelated = b.reserve(1, WORKER_TTL).unwrap();
    assert_eq!(unrelated["chunks"][0]["id"], 1);

    child.0.kill().unwrap();
    assert!(!child.0.wait().unwrap().success());

    // Recovery must retain the charged request even without a response.
    // It must release only the receipt belonging to the terminated scheduler.
    read(cli(root, &["run"]).await);
    let recovered = q.get(id).unwrap();
    assert_eq!(recovered.state, "limited");
    assert_eq!(recovered.chunks_started, 1);
    assert_eq!(recovered.requests_started, 1);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(b.progress().unwrap()["completed"], 0);
    assert!(q.runner().unwrap().receipt(id).unwrap().is_none());

    let available = b.reserve(2, WORKER_TTL).unwrap();
    let chunks = available["chunks"].as_array().unwrap();
    assert_eq!(chunks.len(), 1);
    assert_eq!(chunks[0]["id"], 0);
    let db = rusqlite::Connection::open(b.root().join("state.sqlite")).unwrap();
    let integrity: String = db
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, "ok");
    server.abort();
}
