use super::*;

fn tap(update: i64, name: &str) -> Value {
    json!({"update_id":update,"callback_query":{"from":{"id":101,"is_bot":false},
        "message":{"message_id":3,"date":now()-2*86400,"message_thread_id":7,
        "chat":{"id":101,"type":"private"}},"data":format!("menu:{name}")}})
}

fn message(id: i64, text: &str) -> Value {
    json!({"update_id":id,"message":{"message_thread_id":7,"message_id":id+100,
        "chat":{"id":101,"type":"private"},"from":{"id":101},"text":text}})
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
    let markup = &home["reply_markup"];
    assert_eq!(markup["is_persistent"], true);
    assert_eq!(markup["resize_keyboard"], true);
    assert_eq!(markup["one_time_keyboard"], false);
    let rows = markup["keyboard"].as_array().unwrap();
    assert_eq!(rows.len(), 5);
    let mut names = std::collections::HashSet::new();
    for row in rows {
        let buttons = row.as_array().unwrap();
        assert_eq!(buttons.len(), 2);
        for button in buttons {
            let label = button["text"].as_str().unwrap();
            assert!(!label.starts_with(|c: char| c.is_ascii()) && label.contains(' '));
            assert!(button["callback_data"].is_null());
            let (name, _) = menu::command(&json!({"text":label})).unwrap();
            assert!(names.insert(name));
            if name == "new" {
                continue;
            }
            let response = control(&f, message(10 + names.len() as i64, label)).await?;
            assert_eq!(
                response,
                control(&f, tap(40 + names.len() as i64, name)).await?
            );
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
async fn new_topic_button_starts_while_acknowledgement_is_pending_and_skips_copy() -> Result<()> {
    let mut f = Fixture::new()?;
    let socket = std::net::TcpListener::bind("127.0.0.1:0")?;
    f.api
        .use_mock_telegram(format!("http://{}", socket.local_addr()?));
    let server = std::thread::spawn(move || {
        // Hold both responses until both requests arrive. A serialized
        // callback handler could never get past the first request here.
        let mut ack = None;
        let mut me = None;
        for _ in 0..2 {
            let (mut stream, _) = socket.accept().unwrap();
            let (line, bytes) = mock_read(&mut stream);
            if line.contains("/answerCallbackQuery ") {
                assert_eq!(
                    serde_json::from_slice::<Value>(&bytes).unwrap()["callback_query_id"],
                    "tap"
                );
                ack = Some(stream);
            } else {
                assert!(line.contains("/getMe "));
                me = Some(stream);
            }
        }
        mock_write(
            &mut me.unwrap(),
            200,
            br#"{"ok":true,"result":{"has_topics_enabled":true,"username":"helper_test_bot"}}"#,
        );
        let (mut stream, _) = socket.accept().unwrap();
        let (line, _) = mock_read(&mut stream);
        assert!(line.contains("/createForumTopic "));
        mock_write(&mut ack.unwrap(), 200, br#"{"ok":true,"result":true}"#);
        mock_write(
            &mut stream,
            200,
            br#"{"ok":true,"result":{"message_thread_id":17}}"#,
        );
    });
    let mut new = tap(1, "new");
    new["callback_query"]["id"] = json!("tap");
    let notice = tokio::time::timeout(Duration::from_secs(3), control(&f, new)).await??;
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
    control(&f, message(1, "📝 Make a note")).await?;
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
    control(&f, message(1, "🎙️ Transcribe")).await?;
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
    control(&f, message(1, "📷 Analyze photo")).await?;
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

// Exercise both queues, starting with the control worker and dispatcher asleep.
#[tokio::test]
async fn successive_menu_taps_wake_both_workers() -> Result<()> {
    let mut f = Fixture::new()?;
    let (sent, mut received) = tokio::sync::mpsc::unbounded_channel();
    let socket = std::net::TcpListener::bind("127.0.0.1:0")?;
    f.api
        .use_mock_telegram(format!("http://{}", socket.local_addr()?));
    let server = std::thread::spawn(move || {
        for _ in 0..4 {
            let (mut stream, _) = socket.accept().unwrap();
            let (line, data) = mock_read(&mut stream);
            let body: Value = serde_json::from_slice(&data).unwrap();
            let reply = if line.contains("/answerCallbackQuery ") {
                json!(true)
            } else {
                assert!(line.contains("/sendMessage "));
                assert_eq!(body["message_thread_id"], 7);
                json!({"message_id":42})
            };
            mock_write(
                &mut stream,
                200,
                json!({"ok":true,"result":reply}).to_string().as_bytes(),
            );
            sent.send((std::time::Instant::now(), body)).unwrap();
        }
    });
    let model = f.model();
    let exercise = async {
        for (id, name) in [(1, "help"), (2, "note")] {
            let mut event = tap(id, name);
            event["callback_query"]["id"] = json!(name);
            let start = std::time::Instant::now();
            f.db.ingest(&f.config, &[event.clone(), event])?;
            let mut ack = false;
            let mut reply = false;
            for _ in 0..2 {
                let (when, body) = received.recv().await.unwrap();
                eprintln!(
                    "{name} {} after {:?}",
                    if body["text"].is_string() {
                        "reply"
                    } else {
                        "ack"
                    },
                    when - start
                );
                if body["text"].is_string() {
                    assert_eq!(body["reply_markup"]["force_reply"] == true, name == "note");
                    reply = true;
                } else {
                    assert_eq!(body["callback_query_id"], name);
                    ack = true;
                }
            }
            assert!(reply && ack);
            // Even the second tap must finish before the old fixed
            // 1.1-second inter-message delay. Leave headroom for slow CI.
            assert!(start.elapsed() < Duration::from_millis(900));
        }
        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(())
    };
    tokio::time::timeout(Duration::from_secs(4), async {
        tokio::select! {
            biased;
            result=worker(&model,JobLane::Control)=>result,
            result=dispatch(&f.api,&f.config,&f.db)=>result,
            result=exercise=>result,
        }
    })
    .await??;
    server.join().unwrap();
    Ok(())
}

#[tokio::test]
async fn menu_preempts_queued_pages_and_obeys_telegram_backoff() -> Result<()> {
    let mut f = Fixture::new()?;
    let (sent, mut received) = tokio::sync::mpsc::unbounded_channel();
    let ok = |id| (200, json!({"ok":true,"result":{"message_id":id}}));
    let (base, server) = mock_http(
        [
            ok(41),
            (
                429,
                json!({"ok":false,"error_code":429,"parameters":{"retry_after":1}}),
            ),
            ok(42),
            ok(43),
        ],
        move |_, request, body| {
            assert!(request.contains("/sendMessage "));
            sent.send((Instant::now(), body["text"].as_str().unwrap().to_owned()))
                .unwrap();
        },
    )?;
    f.api.use_mock_telegram(base);
    let db = f.db.conn()?;
    dm(&db, &f.config, "part1", 2, "First page")?;
    dm(&db, &f.config, "part2", 2, "Second page")?;
    let model = f.model();
    let exercise = async {
        let (first, text) = received.recv().await.unwrap();
        assert!(text.starts_with("First page"));
        f.db.ingest(&f.config, &[message(1, "📝 Make a note")])?;
        let (button, text) = received.recv().await.unwrap();
        assert!(text.starts_with(Prompt::Note.question()));
        assert!(button - first < Duration::from_millis(900));
        f.db.ingest(&f.config, &[message(2, "📋 Reminders")])?;
        let (retry, again) = received.recv().await.unwrap();
        assert_eq!(again, text);
        assert!(retry - button >= Duration::from_secs(1));
        let (_, text) = received.recv().await.unwrap();
        assert!(text.starts_with("Scheduled reminders"));
        let status: String =
            db.query_row("SELECT status FROM outbound WHERE key='part2'", [], |r| {
                r.get(0)
            })?;
        assert_eq!(status, "queued");
        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(())
    };
    tokio::time::timeout(Duration::from_secs(6), async {
        tokio::select! {
            biased;
            result=worker(&model,JobLane::Control)=>result,
            result=dispatch(&f.api,&f.config,&f.db)=>result,
            result=exercise=>result,
        }
    })
    .await??;
    server.join().unwrap();
    Ok(())
}

#[test]
fn keyboard_only_reserves_exact_direct_owner_text() -> Result<()> {
    let f = Fixture::new()?;
    let mut forwarded = message(1, "💬 New topic");
    forwarded["message"]["forward_origin"] = json!({"type":"user"});
    let mut photo = message(2, "📊 Status");
    photo["message"].as_object_mut().unwrap().remove("text");
    photo["message"]["caption"] = json!("📊 Status");
    photo["message"]["photo"] = json!([{"file_id":"photo"}]);
    let mut wrong = message(5, "💬 New topic");
    wrong["message"]["from"]["id"] = json!(102);
    let mut other_chat = message(6, "📊 Status");
    other_chat["message"]["chat"]["id"] = json!(202);
    let mut bot = message(7, "📊 Status");
    bot["message"]["via_bot"] = json!({"id":42});
    f.db.ingest(
        &f.config,
        &[
            forwarded,
            photo,
            message(3, "📊 Status update"),
            message(4, "Research"),
            wrong,
            other_chat,
            bot,
        ],
    )?;
    assert!(f.db.job(JobLane::Control)?.is_none());
    for id in 1..=4 {
        let j = f.db.job(JobLane::Request)?.unwrap();
        assert_eq!(j.event["update_id"], id);
        assert!(menu::command(&j.event["message"]).is_none());
    }
    assert!(f.db.job(JobLane::Request)?.is_none());
    Ok(())
}

#[tokio::test]
async fn new_topic_label_opens_topic_without_copying_button_text() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, server) = mock_http(
        [
            (
                200,
                json!({"ok":true,"result":{"has_topics_enabled":true,"username":"test_helper"}}),
            ),
            (200, json!({"ok":true,"result":{"message_thread_id":17}})),
        ],
        |i, req, _| assert!(req.contains(["/getMe ", "/createForumTopic "][i])),
    )?;
    f.api.use_mock_telegram(base);
    let notice = control(&f, message(1, "💬 New topic")).await?;
    server.join().unwrap();
    assert_eq!(
        notice["reply_markup"]["inline_keyboard"][0][0]["url"],
        "https://t.me/test_helper/17"
    );
    assert_eq!(
        f.db.next_outbound()?.unwrap().body,
        menu::home(&f.config, 17)
    );
    assert!(f.db.next_outbound()?.is_none());
    assert!(f.db.job(JobLane::Request)?.is_none());
    Ok(())
}

#[test]
fn keyboard_upgrade_only_once_in_existing_owner_dm() -> Result<()> {
    for existing in [false, true] {
        let f = Fixture::new()?;
        let conn = f.db.conn()?;
        let panel = || {
            conn.execute("INSERT INTO outbound(key,priority,method,body,due,status,sent_id) VALUES ('private-budget:101',3,'sendMessage','{}',0,'sent',42)",[])
        };
        if existing {
            panel()?;
        }
        menu::install_on_upgrade(&f.db, &f.config)?;
        if existing {
            let item = f.db.next_outbound()?.unwrap();
            assert_eq!(item.body["chat_id"], 101);
            assert!(item.body["message_thread_id"].is_null());
            assert_eq!(item.body["reply_markup"]["is_persistent"], true);
            assert_eq!(item.body["disable_notification"], true);
            conn.execute(
                "UPDATE outbound SET status='sent',due=0 WHERE id=?1",
                [item.id],
            )?;
            f.db.purge()?;
        } else {
            panel()?;
        }
        let restarted = Store::new(f.dir.join("test.sqlite"))?;
        menu::install_on_upgrade(&restarted, &f.config)?;
        assert!(restarted.next_outbound()?.is_none());
    }
    Ok(())
}

fn telegram_ok(result: Value) -> (u16, Value) {
    (200, json!({"ok":true,"result":result}))
}

#[tokio::test]
async fn native_menu_only_in_owner_dm_and_all_entries_match_keyboard() -> Result<()> {
    let mut f = Fixture::new()?;
    let (tx, rx) = std::sync::mpsc::channel();
    let owner = telegram_ok(json!({"id":101,"type":"private"}));
    let (base, server) = mock_http(
        [
            owner.clone(),
            telegram_ok(json!([])),
            telegram_ok(json!(true)),
            telegram_ok(json!({"type":"default"})),
            telegram_ok(json!(true)),
            telegram_ok(json!({"has_topics_enabled":false})),
            telegram_ok(json!({"has_topics_enabled":false})),
        ],
        move |i, request, body| {
            let method = [
                "getChat",
                "getMyCommands",
                "setMyCommands",
                "getChatMenuButton",
                "setChatMenuButton",
                "getMe",
                "getMe",
            ][i];
            assert!(request.contains(&format!("/{method} ")));
            match i {
                0 | 3 => assert_eq!(*body, json!({"chat_id":101})),
                1 | 2 => {
                    assert_eq!(body["scope"], json!({"type":"chat","chat_id":101}));
                    if i == 2 {
                        tx.send(body["commands"].clone()).unwrap();
                    }
                }
                4 => assert_eq!(
                    *body,
                    json!({"chat_id":101,"menu_button":{"type":"commands"}})
                ),
                _ => (),
            }
        },
    )?;
    f.api.use_mock_telegram(base);
    menu::install_commands(f.api.clone(), f.config.owner_chat_id).await;
    let commands = rx.try_recv()?;
    let commands = commands.as_array().unwrap();
    assert_eq!(commands.len(), 10);
    let home = menu::home(&f.config, 7);
    for (i, entry) in commands.iter().enumerate() {
        let name = entry["command"].as_str().unwrap();
        assert_eq!(
            name,
            [
                "research",
                "photo",
                "image",
                "edit",
                "note",
                "transcribe",
                "remind",
                "reminders",
                "status",
                "new"
            ][i]
        );
        let label = home["reply_markup"]["keyboard"][i / 2][i % 2]["text"]
            .as_str()
            .unwrap();
        assert_eq!(entry["description"], label);
        let id = 10 + i as i64;
        let response = control(&f, message(id, &format!("/{name}"))).await?;
        assert_eq!(response["message_thread_id"], 7);
        assert_eq!(response, control(&f, message(id + 10, label)).await?);
    }
    server.join().unwrap();
    assert!(f.db.job(JobLane::Request)?.is_none());
    assert_eq!(
        f.db.conn()?
            .query_row("SELECT count(*) FROM usage", [], |r| r.get::<_, i64>(0))?,
        0
    );

    // Startup with matching settings makes no changes.
    let (base, server) = mock_http(
        [
            owner,
            telegram_ok(json!(commands)),
            telegram_ok(json!({"type":"commands"})),
        ],
        |i, req, _| {
            assert!(req.contains(["/getChat ", "/getMyCommands ", "/getChatMenuButton "][i]))
        },
    )?;
    f.api.use_mock_telegram(base);
    menu::install_commands(f.api.clone(), 101).await;
    server.join().unwrap();
    Ok(())
}

#[tokio::test]
async fn native_menu_rechecks_after_backoff_and_never_registers_in_wrong_chat() -> Result<()> {
    let mut f = Fixture::new()?;
    let (base, server) = mock_http(
        [
            (429, json!({"ok":false,"parameters":{"retry_after":1}})),
            telegram_ok(json!({"id":101,"type":"group"})),
            telegram_ok(json!({"id":102,"type":"private"})),
            (403, json!({"ok":false})),
        ],
        |_, req, body| {
            assert!(req.contains("/getChat "));
            assert_eq!(*body, json!({"chat_id":101}));
        },
    )?;
    f.api.use_mock_telegram(base);
    let start = Instant::now();
    for _ in 0..3 {
        menu::install_commands(f.api.clone(), 101).await;
    }
    assert!(start.elapsed() >= Duration::from_secs(1));
    server.join().unwrap();
    let home = control(&f, message(1, "/menu")).await?;
    assert_eq!(home["reply_markup"]["is_persistent"], true);
    Ok(())
}

#[tokio::test]
async fn native_commands_preserve_arguments_and_do_not_trust_forwarded_text() -> Result<()> {
    let f = Fixture::new()?;
    let mut forwarded = message(1, "/image");
    forwarded["message"]["forward_origin"] = json!({"type":"user"});
    let mut wrong = message(2, "/research");
    wrong["message"]["from"]["id"] = json!(102);
    f.db.ingest(
        &f.config,
        &[
            forwarded,
            wrong,
            message(3, "/image blue boat"),
            message(4, "/note buy milk"),
            message(5, "/research pricing"),
            message(6, "/remind in two hours"),
            message(7, "/edit add rain"),
        ],
    )?;
    assert!(f.db.job(JobLane::Control)?.is_none());
    for id in [1, 3, 4, 5, 6, 7] {
        let j = f.db.job(JobLane::Request)?.unwrap();
        assert_eq!(j.event["update_id"], id);
    }
    assert!(f.db.job(JobLane::Request)?.is_none());
    let mut main = message(8, "/image ");
    main["message"]["message_thread_id"] = Value::Null;
    let reply = control(&f, main).await?;
    assert_eq!(reply["text"], Prompt::Draw.question());
    assert!(reply["message_thread_id"].is_null());
    assert_eq!(reply["reply_markup"]["force_reply"], true);
    Ok(())
}
