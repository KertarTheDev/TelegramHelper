use super::*;

fn tap(update: i64, name: &str) -> Value {
    json!({"update_id":update,"callback_query":{"from":{"id":101,"is_bot":false},
        "message":{"message_id":3,"date":now()-2*86400,"message_thread_id":7,
        "chat":{"id":101,"type":"private"}},"data":format!("menu:{name}")}})
}

async fn control(f: &Fixture, update: Value) -> Result<Value> {
    f.db.ingest(&f.config, &[update.clone(), update])?;
    let mut job = f.db.job(JobLane::Control)?.unwrap();
    owner_control(&f.model(), &mut job).await?;
    f.db.finish(job.id, false)?;
    assert!(f.db.job(JobLane::Control)?.is_none());
    Ok(f.db.next_outbound()?.unwrap().body)
}

#[tokio::test]
async fn reusable_menu_routes_icons_to_current_topic_without_paid_calls() -> Result<()> {
    let f = Fixture::new()?;
    let db = f.db.conn()?;
    remember(&db, 101, 7, 50, "user", "after menu")?;
    remember(&db, 101, 8, 51, "user", "different topic")?;
    let home = control(
        &f,
        json!({"update_id":1,"message":{"message_thread_id":7,"message_id":52,
        "chat":{"id":101,"type":"private"},"from":{"id":101},"text":"/menu"}}),
    )
    .await?;
    let rows = home["reply_markup"]["inline_keyboard"].as_array().unwrap();
    assert_eq!(rows.len(), 5);
    let mut names = std::collections::HashSet::new();
    for row in rows {
        let buttons = row.as_array().unwrap();
        assert_eq!(buttons.len(), 2);
        for button in buttons {
            let label = button["text"].as_str().unwrap();
            assert!(!label.starts_with(|c: char| c.is_ascii()) && label.contains(' '));
            let data = button["callback_data"].as_str().unwrap();
            assert!(data.len() <= 64);
            let name = data.strip_prefix("menu:").unwrap();
            assert!(names.insert(name));
            if name == "new" {
                continue;
            }
            let response = control(&f, tap(10 + names.len() as i64, name)).await?;
            assert_eq!(response["message_thread_id"], 7);
            match name {
                "status" => assert!(response["text"].as_str().unwrap().contains("1 messages")),
                "reminders" => assert!(
                    response["text"]
                        .as_str()
                        .unwrap()
                        .contains("Scheduled reminders")
                ),
                _ => assert_eq!(response["reply_markup"]["force_reply"], true),
            }
        }
    }
    assert!(names.contains("new"));
    assert_eq!(control(&f, tap(30, "help")).await?, home);
    assert_eq!(control(&f, tap(31, "help")).await?, home);
    let mut bot = tap(32, "help");
    bot["callback_query"]["from"]["is_bot"] = json!(true);
    let mut wrong = tap(33, "status");
    wrong["callback_query"]["from"]["id"] = json!(202);
    f.db.ingest(&f.config, &[bot, wrong, tap(34, "unknown")])?;
    let mut unknown = f.db.job(JobLane::Control)?.unwrap();
    assert_eq!(unknown.event["update_id"], 34);
    owner_control(&f.model(), &mut unknown).await?;
    assert!(f.db.next_outbound()?.is_none());
    assert!(f.db.job(JobLane::Request)?.is_none());
    assert_eq!(
        db.query_row("SELECT count(*) FROM usage", [], |r| r.get::<_, i64>(0))?,
        0
    );
    Ok(())
}

#[tokio::test]
async fn new_topic_button_acknowledges_before_creation_and_skips_copy() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, server) = mock_http(
        [
            (200, json!({"ok":true,"result":true})),
            (
                200,
                json!({"ok":true,"result":{"has_topics_enabled":true,"username":"helper_test_bot"}}),
            ),
            (200, json!({"ok":true,"result":{"message_thread_id":17}})),
        ],
        |i, request, body| match i {
            0 => assert_eq!(body["callback_query_id"], "tap"),
            1 => assert!(request.contains("/getMe ")),
            _ => assert!(request.contains("/createForumTopic ")),
        },
    )?;
    f.api.use_mock_telegram(base);
    let mut new = tap(1, "new");
    new["callback_query"]["id"] = json!("tap");
    let notice = control(&f, new).await?;
    server.join().unwrap();
    assert_eq!(
        notice["reply_markup"]["inline_keyboard"][0][0]["text"],
        "💬 Open topic"
    );
    assert_eq!(
        f.db.next_outbound()?.unwrap().body,
        menu::home(&f.config, 17)
    );
    assert!(f.db.next_outbound()?.is_none());
    Ok(())
}

#[tokio::test]
async fn delayed_prompt_only_selects_mode_for_explicit_same_topic_reply() -> Result<()> {
    let mut f = Fixture::new()?;
    control(&f, tap(1, "note")).await?;
    f.db.conn()?.execute(
        "UPDATE outbound SET status='sent',sent_id=12,due=?1",
        [now() - 8 * 86400],
    )?;
    f.db.purge()?;
    f.db = Store::new(f.dir.join("test.sqlite"))?;
    let server = mock_openai(
        &mut f.api,
        [
            text_response(r#"{"search":false,"query":null}"#),
            text_response("Ordinary answer"),
            text_response(r#"{"note":"Bring the map."}"#),
        ],
        |_, _, _| {},
    )?;
    for i in 0..2 {
        let mut msg = json!({"message_id":20+i,"message_thread_id":7,"chat":{"id":101,"type":"private"},"from":{"id":101},"text":"Bring the map."});
        if i == 1 {
            msg["reply_to_message"] =
                json!({"message_id":12,"message_thread_id":7,"chat":{"id":101,"type":"private"}});
        }
        f.db.ingest(&f.config, &[json!({"update_id":2+i,"message":msg})])?;
        let mut job = f.db.job(JobLane::Request)?.unwrap();
        private(&f.model(), &mut job).await?;
        let body = f.db.next_outbound()?.unwrap().body;
        if i == 0 {
            assert_eq!(body["text"], "Ordinary answer");
        } else {
            assert_eq!(body["text"], "Note\nBring the map.");
            job.event["message"]["message_thread_id"] = json!(9);
            assert!(menu::replied_prompt(&f.model(), &job)?.is_none());
        }
    }
    server.join().unwrap();
    Ok(())
}

#[tokio::test]
async fn transcription_shortcut_keeps_spoken_commands_as_quoted_material() -> Result<()> {
    let mut f = Fixture::new()?;
    control(&f, tap(1, "transcribe")).await?;
    f.db.conn()?
        .execute("UPDATE outbound SET status='sent',sent_id=12", [])?;
    let raw = |v: Value| v.to_string().into_bytes();
    let (base, server) = mock_http_raw(
        [
            (200, raw(json!({"ok":true,"result":{"file_path":"a.ogg"}}))),
            (200, b"OggSfake".to_vec()),
            (200, raw(json!({"text":"/remind call in 10 minutes"}))),
        ],
        |_, _, _| {},
    )?;
    f.api.use_mock_telegram(base.clone());
    f.api.use_mock_openai(base);
    f.db.ingest(&f.config,&[json!({"update_id":2,"message":{"message_id":13,"message_thread_id":7,
        "chat":{"id":101,"type":"private"},"from":{"id":101},"voice":{"file_id":"v","duration":8},
        "reply_to_message":{"message_id":12,"message_thread_id":7,"chat":{"id":101,"type":"private"}}}})])?;
    let mut job = f.db.job(JobLane::Request)?.unwrap();
    private(&f.model(), &mut job).await?;
    server.join().unwrap();
    let body = f.db.next_outbound()?.unwrap().body;
    assert_eq!(body["delete_after_delivery"], 13);
    assert_eq!(body["text"], "Transcript\n/remind call in 10 minutes");
    assert!(f.db.next_outbound()?.is_none());
    Ok(())
}

#[tokio::test]
async fn analyze_shortcut_handles_photo_without_caption() -> Result<()> {
    let mut f = Fixture::new()?;
    control(&f, tap(1, "photo")).await?;
    f.db.conn()?
        .execute("UPDATE outbound SET status='sent',sent_id=12", [])?;
    let raw = |v: Value| v.to_string().into_bytes();
    let (base, server) = mock_http_raw(
        [
            (
                200,
                raw(json!({"ok":true,"result":{"file_path":"photo/example.jpg"}})),
            ),
            (200, b"\xff\xd8\xffvision".to_vec()),
            (200, raw(text_response("A bicycle."))),
        ],
        |i, _, bytes| {
            if i == 2 {
                let body = serde_json::from_slice::<Value>(bytes).unwrap();
                assert_eq!(body["input"][0]["content"][1]["type"], "input_image");
            }
        },
    )?;
    f.api.use_mock_telegram(base.clone());
    f.api.use_mock_openai(base);
    f.db.ingest(&f.config,&[json!({"update_id":2,"message":{"message_id":13,"message_thread_id":7,
        "chat":{"id":101,"type":"private"},"from":{"id":101},"photo":[{"file_id":"example"}],
        "reply_to_message":{"message_id":12,"message_thread_id":7,"chat":{"id":101,"type":"private"}}}})])?;
    let mut job = f.db.job(JobLane::Request)?.unwrap();
    private(&f.model(), &mut job).await?;
    server.join().unwrap();
    assert_eq!(f.db.next_outbound()?.unwrap().body["text"], "A bicycle.");
    Ok(())
}
