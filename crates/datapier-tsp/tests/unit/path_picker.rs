use super::*;

#[test]
fn identical_query_names_resolve_within_each_pane() {
    let first = std::env::temp_dir().join("项目 A");
    let second = std::env::temp_dir().join("项目 B");
    for base in [&first, &second] {
        let expected = base.join("sql").join("check.sql");
        assert_eq!(query_path(Some(base), "sql/check.sql").unwrap(), expected);
        assert_eq!(
            query_path(Some(base), expected.to_str().unwrap()).unwrap(),
            expected
        );
    }
    assert_eq!(
        query_path(None, "sql/check.sql").unwrap(),
        Path::new("sql/check.sql")
    );
    #[cfg(windows)]
    for ambiguous in [r"C:check.sql", r"\check.sql"] {
        assert!(query_path(Some(&first), ambiguous).is_err());
    }
}

#[test]
fn listing_preserves_unicode_and_filters_files_without_hiding_folders() {
    let directory = std::env::temp_dir().join(format!("datapier-picker-{}", Uuid::new_v4()));
    std::fs::create_dir_all(directory.join("子目录")).unwrap();
    std::fs::write(directory.join("测试 文件.SQL"), "SELECT 1;").unwrap();
    std::fs::write(directory.join("other.txt"), "text").unwrap();
    let listing = list_directory(Browse {
        directory: None,
        initial: Some(directory.join("new.sql")),
        base: None,
        folders_only: false,
        extensions: "sql".into(),
        filter: String::new(),
        windowed: false,
    })
    .unwrap();
    assert_eq!(listing.directory, directory);
    assert!(listing.error.is_none());
    assert_eq!(
        listing
            .entries
            .iter()
            .map(|entry| (entry.name.as_str(), entry.folder))
            .collect::<Vec<_>>(),
        [("子目录", true), ("测试 文件.SQL", false)]
    );
    assert_eq!(
        std::fs::read_to_string(directory.join("测试 文件.SQL")).unwrap(),
        "SELECT 1;"
    );
    assert!(!directory.join("new.sql").exists());
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn batch_selection_appends_in_order_without_touching_configured_rows() {
    let mut app = App::new("picker-test".into());
    app.create_query_tab();
    app.workbench.transfer.files = 1;
    app.field_set(&app.transfer_key("mode"), "import");
    app.field_set(&app.transfer_key("file-0"), "original.csv");
    app.field_set(&app.transfer_key("file-format-0"), "csv");
    app.field_set(&app.transfer_key("file-mapping-0"), "id:id");
    let base = std::env::temp_dir();
    let selected = [base.join("second.JSON"), base.join("third.csv")];
    app.append_transfer_paths(selected.to_vec()).unwrap();
    assert_eq!(app.workbench.transfer.files, 3);
    assert_eq!(app.field(&app.transfer_key("file-0")), "original.csv");
    assert_eq!(app.field(&app.transfer_key("file-mapping-0")), "id:id");
    for (index, path) in selected.iter().enumerate() {
        assert_eq!(
            app.field(&app.transfer_key(&format!("file-{}", index + 1))),
            path.to_str().unwrap()
        );
    }
    assert_eq!(app.field(&app.transfer_key("file-format-1")), "json");
    assert_eq!(app.field(&app.transfer_key("file-format-2")), "csv");
}

#[tokio::test]
async fn windowed_picker_uses_new_snapshot_and_confirms_the_last_file() {
    let directory = std::env::temp_dir().join(format!("datapier-picker-{}", Uuid::new_v4()));
    std::fs::create_dir(&directory).unwrap();
    for index in 0..370 {
        std::fs::File::create(directory.join(format!("{index:03}.csv"))).unwrap();
    }
    let mut app = App::new("picker-window-test".into());
    app.picker_window_supported = true;
    app.field_set("path", directory.to_str().unwrap());
    let (backend, mut requests, _) = Backend::scripted();
    assert!(app.open_path_picker("browse-path:file:csv:path", &backend));
    let first = requests.try_recv().unwrap();
    let result = run_request(first.params).await;
    assert!(app.path_picker_reply(&backend, &first.tag[REPLY_PREFIX.len()..], result));
    let view = app.path_picker_view().unwrap();
    assert_eq!(view.props()["window"], json!({ "at": 0, "size": 370 }));
    assert_eq!(view.props()["order"].as_array().unwrap().len(), ROW_LIMIT);
    let node_id = format!("layer.{}", app.path_picker.as_ref().unwrap().node_key());
    let event = |value: Value| tern_sdk::Event::decode(value.as_object().unwrap().clone());
    assert!(app.path_picker_event(
        &event(json!({"ev":"range","id":node_id,"from":350,"to":370})),
        &backend
    ));
    let view = app.path_picker_view().unwrap();
    let item = view.props()["order"].as_array().unwrap().last().unwrap();
    assert_eq!(
        view.props()["items"].as_array().unwrap().last().unwrap()["label"],
        "369.csv"
    );
    assert!(app.path_picker_event(
        &event(json!({"ev":"select","id":node_id,"item":item})),
        &backend
    ));
    app.path_picker_action("choose", &backend);
    let choose = requests.try_recv().unwrap();
    let result = run_request(choose.params).await;
    app.path_picker_action("cancel", &backend);
    assert!(app.open_path_picker("browse-path:file:csv:path", &backend));
    assert!(!app.path_picker_reply(&backend, &choose.tag[REPLY_PREFIX.len()..], result));
    assert!(!app.path_picker_event(
        &event(json!({"ev":"range","id":node_id,"from":350,"to":370})),
        &backend
    ));

    let second = requests.try_recv().unwrap();
    let result = run_request(second.params).await;
    assert!(app.path_picker_reply(&backend, &second.tag[REPLY_PREFIX.len()..], result));
    app.path_picker.as_mut().unwrap().selected = 369;
    app.path_picker_action("choose", &backend);
    let choose = requests.try_recv().unwrap();
    let removed = directory.join("369.csv");
    std::fs::remove_file(&removed).unwrap();
    let result = run_request(choose.params).await;
    assert!(app.path_picker_reply(&backend, &choose.tag[REPLY_PREFIX.len()..], result));
    assert_eq!(app.field("path"), directory.to_str().unwrap());
    assert!(app.path_picker.as_ref().unwrap().error.is_some());

    std::fs::File::create(&removed).unwrap();
    app.path_picker_action("choose", &backend);
    let choose = requests.try_recv().unwrap();
    let result = run_request(choose.params).await;
    assert!(app.path_picker_reply(&backend, &choose.tag[REPLY_PREFIX.len()..], result));
    assert_eq!(app.field("path"), removed.to_str().unwrap());
    assert!(app.path_picker.is_none());
    std::fs::remove_dir_all(directory).unwrap();
}

#[tokio::test]
async fn invalid_batch_paths_are_removed_before_explicit_retry() {
    let root = std::env::temp_dir().join(format!("datapier-picker-{}", Uuid::new_v4()));
    let first = root.join("a/valid.csv");
    let missing = root.join("b/missing.csv");
    std::fs::create_dir_all(first.parent().unwrap()).unwrap();
    std::fs::create_dir_all(missing.parent().unwrap()).unwrap();
    std::fs::write(&first, "valid").unwrap();
    let mut app = App::new("picker-batch-test".into());
    app.create_query_tab();
    app.workbench.transfer.files = 0;
    let (backend, mut requests, _) = Backend::scripted();
    assert!(app.open_path_picker("browse-path:multiple:csv:path", &backend));
    requests.try_recv().unwrap();
    app.path_picker.as_mut().unwrap().marked = vec![first.clone(), missing.clone()];
    app.path_picker_action("choose", &backend);
    let choose = requests.try_recv().unwrap();
    let result = run_request(choose.params).await;
    assert_eq!(
        result.as_ref().unwrap_err().details["invalid_paths"],
        json!([missing])
    );
    assert!(app.path_picker_reply(&backend, &choose.tag[REPLY_PREFIX.len()..], result));
    let picker = app.path_picker.as_ref().unwrap();
    assert_eq!(picker.marked, vec![first.clone()]);
    assert!(picker.error.is_some());
    assert_eq!(app.workbench.transfer.files, 0);
    app.path_picker_action("choose", &backend);
    let choose = requests.try_recv().unwrap();
    let result = run_request(choose.params).await;
    assert!(app.path_picker_reply(&backend, &choose.tag[REPLY_PREFIX.len()..], result));
    assert!(app.path_picker.is_none());
    assert_eq!(
        app.field(&app.transfer_key("file-0")),
        first.to_str().unwrap()
    );
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn scan_limit_allows_only_exact_valid_name() {
    let root = std::env::temp_dir().join(format!("datapier-picker-{}", Uuid::new_v4()));
    std::fs::create_dir(&root).unwrap();
    std::fs::write(root.join("target.csv"), "").unwrap();
    std::fs::write(root.join("other.txt"), "").unwrap();
    let scan = |filter: &str, folders_only: bool| {
        let mut listing = Listing {
            directory: root.clone(),
            entries: vec![],
            truncated: false,
            scan_truncated: false,
            skipped_names: false,
            initial_is_dir: false,
            error: None,
        };
        scan_directory_with_limit("csv", folders_only, filter, true, &mut listing, 0).unwrap();
        listing
    };
    let found = scan("target.csv", false);
    assert!(found.truncated && found.scan_truncated);
    assert_eq!(found.entries.len(), 1);
    assert_eq!(found.entries[0].name, "target.csv");
    for filter in ["target", "other.txt", "../target.csv", ""] {
        assert!(scan(filter, false).entries.is_empty());
    }
    assert!(scan("target.csv", true).entries.is_empty());
    std::fs::remove_dir_all(root).unwrap();
}

#[tokio::test]
async fn stale_snapshot_can_only_cancel_its_own_picker() {
    let mut app = App::new("picker-stale-cancel".into());
    app.picker_window_supported = true;
    let (backend, mut requests, _) = Backend::scripted();
    assert!(app.open_path_picker("browse-path:file:csv:path", &backend));
    let first = requests.try_recv().unwrap();
    let old_id = format!("layer.{}", app.path_picker.as_ref().unwrap().node_key());
    let result = run_request(first.params).await;
    app.path_picker_reply(&backend, &first.tag[REPLY_PREFIX.len()..], result);
    app.path_picker.as_mut().unwrap().request(&backend, None);
    let event = |value: Value| tern_sdk::Event::decode(value.as_object().unwrap().clone());
    assert!(!app.path_picker_event(
        &event(json!({"ev":"action","id":old_id,"act":"choose"})),
        &backend
    ));
    assert!(!app.path_picker_event(
        &event(json!({"ev":"select","id":old_id,"item":"0.0"})),
        &backend
    ));
    assert!(!app.path_picker_event(
        &event(json!({"ev":"range","id":old_id,"from":0,"to":1})),
        &backend
    ));
    assert!(app.path_picker_event(
        &event(json!({"ev":"action","id":old_id,"act":"cancel"})),
        &backend
    ));
    assert!(app.path_picker.is_none());
    assert!(app.open_path_picker("browse-path:file:csv:path", &backend));
    assert!(!app.path_picker_event(
        &event(json!({"ev":"action","id":old_id,"act":"cancel"})),
        &backend
    ));
    assert!(app.path_picker.is_some());
}
