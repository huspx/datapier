use super::*;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use datapier_core::model::Value as V;

#[cfg(target_os = "macos")]
#[test]
fn history_times_use_the_offset_at_each_timestamp() {
    const MARKER: &str = "DATAPIER_TEST_HISTORY_DST_CHILD";
    if std::env::var_os(MARKER).is_none() {
        // 为本次测试单独指定 TZ，避免并行测试的系统时区被修改。
        let module = module_path!().split_once("::").unwrap().1;
        let test = format!("{module}::history_times_use_the_offset_at_each_timestamp");
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", &test])
            .env(MARKER, "1")
            .env("TZ", "America/New_York")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success() && stdout.contains("1 passed"),
            "{stdout}"
        );
        return;
    }
    let history = |seconds| timestamp_text(Some(&json!(seconds)));
    assert_eq!(history(1_710_053_999), "2024-03-10 01:59:59");
    assert_eq!(history(1_710_054_000), "2024-03-10 03:00:00");
    assert_eq!(
        local_timestamp(1_710_054_000, true).as_deref(),
        Some("2024-03-10 03:00:00 -04:00"),
    );
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[test]
fn history_times_follow_replaced_timezone_file() {
    const CHILD: &str = "DATAPIER_TEST_HISTORY_TZ_FILE";
    if let Some(path) = std::env::var_os(CHILD) {
        let file = std::path::PathBuf::from(path);
        let history = || local_timestamp(1_710_054_000, true).unwrap();
        assert_eq!(history(), "2024-03-10 07:00:00 +00:00");
        let replacement = file.with_extension("next");
        std::fs::copy("/usr/share/zoneinfo/America/New_York", &replacement).unwrap();
        std::fs::rename(replacement, file).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(1));
        assert_eq!(history(), "2024-03-10 03:00:00 -04:00");
        return;
    }

    let directory =
        std::env::temp_dir().join(format!("datapier-timezone-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&directory).unwrap();
    let file = directory.join("localtime");
    std::fs::copy("/usr/share/zoneinfo/Etc/UTC", &file).unwrap();
    let module = module_path!().split_once("::").unwrap().1;
    let test = format!("{module}::history_times_follow_replaced_timezone_file");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &test])
        .env(CHILD, &file)
        .env("TZ", &file)
        .output();
    std::fs::remove_dir_all(directory).unwrap();
    let output = output.unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "{stdout}"
    );
}

fn find_class<'a>(node: &'a Node<Msg>, class: &str) -> Option<&'a Node<Msg>> {
    if node.props().get("class").and_then(|value| value.as_str()) == Some(class) {
        return Some(node);
    }
    node.child_nodes()
        .iter()
        .find_map(|child| find_class(child, class))
}

#[test]
fn redis_edit_dialog_preserves_multiline_values_and_member_controls() {
    fn value_control<'a>(node: &'a Node<Msg>, text: &str) -> Option<&'a Node<Msg>> {
        if matches!(node.kind(), "input" | "editor")
            && node.props().get("text").and_then(Value::as_str) == Some(text)
        {
            return Some(node);
        }
        node.child_nodes()
            .iter()
            .find_map(|child| value_control(child, text))
    }

    let mut app = App::new("redis-multiline-dialog".into());
    app.profile_form(None);
    app.field_set("provider", "redis");
    app.field_set("access", "read_write");
    app.profile = Some(app.form_profile().unwrap());
    app.edit_token = Some(json!(uuid::Uuid::new_v4()));
    app.browse_result = true;
    app.field_set("redis_score", "1.5");
    let text = "first line\n第二行";
    for (operation, field) in [
        ("list_set", "redis_value"),
        ("hash_set", "redis_value"),
        ("set_add", "redis_member"),
        ("zset_set", "redis_member"),
    ] {
        app.field_set("operation", operation);
        app.field_set(field, text);
        let dialog = dialogs::overlay(&app, "redis");
        let control = value_control(&dialog, text).unwrap();
        assert_eq!(control.kind(), "editor", "{operation}");
        assert_eq!(
            control.props().get("text").and_then(Value::as_str),
            Some(text)
        );
        if operation == "zset_set" {
            let score = value_control(&dialog, "1.5").unwrap();
            assert_eq!(score.kind(), "input");
        }
    }
}

#[test]
fn redis_import_uses_connection_permission_without_selected_key() {
    let mut app = App::new("redis-empty-import".into());
    app.profile_form(None);
    app.field_set("provider", "redis");
    app.field_set("access", "read_write");
    app.profile = Some(app.form_profile().unwrap());
    app.session = Some(json!({"session_id":uuid::Uuid::new_v4()}));
    assert!(app.target.is_none());
    assert!(app.edit_token.is_none());
    assert!(import_writable(&app));
    app.profile.as_mut().unwrap().access_mode = datapier_core::model::AccessMode::ReadOnly;
    assert!(!import_writable(&app));
}

#[test]
fn schema_view_preserves_comments_and_empty_values() {
    let mut app = App::new("test".into());
    let comment = "字段\n第二行 {value} 和中文";
    app.schema = Some(json!({
        "columns": [
            {"name": "with_comment", "comment": comment},
            {"name": "null_comment", "comment": null},
            {"name": "empty_comment", "comment": ""},
            {"name": "missing_comment"}
        ]
    }));
    let view = View::new().main(vec![schema_panel(&app)]);
    let root = view.regions()[0].unwrap();
    let panel = find_class(root, "schema-panel").unwrap();
    let comments: Vec<_> = panel
        .child_nodes()
        .iter()
        .filter_map(|row| find_class(row, "schema-comment"))
        .map(|comment| {
            comment
                .props()
                .get("text")
                .and_then(|v| v.as_str())
                .unwrap_or("")
        })
        .collect();
    assert_eq!(comments, [comment, "", "", ""]);
}

#[test]
fn limited_scan_is_not_shown_as_complete_or_empty_match() {
    fn texts(node: &Node<Msg>, out: &mut Vec<String>) {
        if let Some(text) = node.props().get("text").and_then(Value::as_str) {
            out.push(text.to_owned());
        }
        for child in node.child_nodes() {
            texts(child, out);
        }
    }
    let (backend, _, _) = crate::backend::Backend::scripted();
    let mut app = App::new("redis-limited".into());
    app.profile_form(None);
    app.field_set("provider", "redis");
    app.profile = Some(app.form_profile().unwrap());
    app.response(
        crate::backend::Response {
            tag: "resource.list".into(),
            result: Ok(json!({
                "resources":[], "cursor":null, "complete":false, "resource_limited":true
            })),
        },
        &backend,
    );
    let view = View::new().main(vec![redis_browser(&app)]);
    let mut actual = Vec::new();
    texts(view.regions()[0].unwrap(), &mut actual);
    let limited = crate::i18n::tr("扫描受内存限制，结果不完整");
    assert!(actual.iter().any(|text| text.contains(limited.as_ref())));
    assert!(
        !actual
            .iter()
            .any(|text| text == crate::i18n::tr("没有匹配的 key").as_ref())
    );
    assert!(!app.workbench.query_ui.redis_scan_complete);
    assert!(app.workbench.query_ui.redis_scan_limited);
}

#[test]
fn tree_shows_all_loaded_keys() {
    let mut app = App::new("test".into());
    app.workbench.tree = true;
    app.resources = (0..450)
        .map(|index| datapier_core::model::Resource {
            name: format!("flat{index:03}"),
            kind: "string".into(),
            database: None,
            key_b64: None,
            data: Value::Null,
        })
        .collect();
    app.workbench.redis_tree.reset(&app.resources);
    fn labels(node: &Node<Msg>, output: &mut Vec<String>) {
        if node.props().get("class").and_then(Value::as_str) == Some("key-name") {
            output.push(node.props()["text"].as_str().unwrap().to_owned());
        }
        for child in node.child_nodes() {
            labels(child, output);
        }
    }
    let view = View::new().main(vec![redis_browser(&app)]);
    let mut actual = Vec::new();
    labels(view.regions()[0].unwrap(), &mut actual);
    let expected: Vec<_> = (0..450).map(|index| format!("flat{index:03}")).collect();
    assert_eq!(actual, expected);
}

#[test]
fn cli_reply_preserves_unicode_binary_and_large_integer() {
    let reply = V::Json(json!([
        {"type":"bytes","value":STANDARD.encode("中文😀")},
        {"type":"bytes","value":STANDARD.encode([0xff, 0x00])},
        {"type":"integer","value":"9223372036854775807"},
        {"type":"missing"}
    ]));
    assert_eq!(
        value_text(&reply, true),
        "1) 中文😀\n2) base64:/wA=\n3) 9223372036854775807\n4) (nil)"
    );
}

#[test]
fn cli_reply_distinguishes_empty_array_from_missing() {
    assert_eq!(value_text(&V::Json(json!([])), true), "[]");
    assert_eq!(
        value_text(&V::Json(json!({"type":"missing"})), true),
        "(nil)"
    );
}
