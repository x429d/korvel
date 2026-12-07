use app::jobs::LogRequestJob;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn queue_test_endpoint_dispatches_job_with_delay(app: Application) {
    let queue = queue::fake();

    app.get("/api/queue-test?sample=1")
        .await
        .assert_ok()
        .assert_json_matches(|json| {
            json.equals("message", "Job dispatched successfully")
                .has("queued_at")
                .scope("data", |data| {
                    data.equals("method", "GET")
                        .has("url")
                        .has("ip")
                        .has("user_agent")
                        .equals("payload", json!({ "sample": "1" }))
                })
        });

    queue.assert_pushed_where::<LogRequestJob>(|job| {
        job.delay() == 1.seconds() && job.request_data["method"] == "GET"
    });
}

#[laravel::test]
async fn queue_test_post_endpoint_forwards_json_payload(app: Application) {
    let queue = queue::fake();

    app.post("/api/queue-test")
        .json(json!({ "test_key": "test_value", "number": 123 }))
        .await
        .assert_ok()
        .assert_json_matches(|json| {
            json.equals("message", "Job dispatched successfully")
                .has("queued_at")
                .scope("data", |data| {
                    data.equals("method", "POST")
                        .equals(
                            "payload",
                            json!({ "test_key": "test_value", "number": 123 }),
                        )
                        .etc()
                })
        });

    queue.assert_pushed_times::<LogRequestJob>(1);
}

#[laravel::test]
async fn log_request_job_executes_cleanly(app: Application) {
    let job = LogRequestJob {
        request_data: json!({
            "method": "POST",
            "url": "http://localhost/api/queue-test",
            "ip": "127.0.0.1",
            "user_agent": "Test Agent",
            "payload": { "test": "data" },
        }),
    };

    app.job(job).await.assert_succeeded();
}
