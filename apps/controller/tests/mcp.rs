use serde_json::{json, Value};
use winbridge_controller::mcp;
use winbridge_core::controller_config::ControllerConfig;

fn config(temp: &tempfile::TempDir) -> ControllerConfig {
    serde_json::from_value(json!({"schemaVersion":1,"instanceId":"mcp-test","nodeId":"debian","stateDirectory":temp.path().join("state"),"controller":{"listenAddress":"127.0.0.1:1143","workerNodeId":"test-worker"}})).unwrap()
}
fn init(version: &str) -> Value {
    json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":version,"capabilities":{},"clientInfo":{"name":"test","version":"1"}}})
}
async fn exchange(bytes: &[u8]) -> (Vec<Value>, Result<(), String>) {
    let temp = tempfile::tempdir().unwrap();
    let mut output = Vec::new();
    let result = mcp::run(config(&temp), bytes, &mut output).await;
    let messages = std::str::from_utf8(&output)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    (messages, result)
}
fn lines(messages: &[Value]) -> Vec<u8> {
    messages
        .iter()
        .flat_map(|m| {
            let mut bytes = serde_json::to_vec(m).unwrap();
            bytes.push(b'\n');
            bytes
        })
        .collect()
}

#[tokio::test]
async fn lifecycle_pins_version_and_enforces_initialization_with_clean_stdout() {
    let input = lines(&[
        json!({"jsonrpc":"2.0","id":"early","method":"tools/list"}),
        json!({"jsonrpc":"2.0","id":"ping","method":"ping"}),
        init("future-unsupported"),
        json!({"jsonrpc":"2.0","id":"not-ready","method":"tools/list"}),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
        json!({"jsonrpc":"2.0","id":"catalog","method":"tools/list"}),
        init(mcp::VERSION),
        json!({"jsonrpc":"2.0","id":"unsupported","method":"resources/list"}),
    ]);
    let (replies, result) = exchange(&input).await;
    result.unwrap();
    assert_eq!(replies.len(), 7);
    assert_eq!(replies[0]["error"]["code"], -32000);
    assert_eq!(replies[1]["result"], json!({}));
    assert_eq!(replies[2]["result"]["protocolVersion"], mcp::VERSION);
    assert_eq!(
        replies[2]["result"]["capabilities"],
        json!({"tools":{"listChanged":false}})
    );
    assert_eq!(replies[3]["error"]["code"], -32000);
    assert!(replies[4]["result"]["tools"].as_array().unwrap().len() > 20);
    assert_eq!(replies[5]["error"]["code"], -32602);
    assert_eq!(replies[6]["error"]["code"], -32601);
}
#[tokio::test]
async fn malformed_input_partial_eof_batches_and_frame_limits_do_not_dispatch() {
    let mut input = b"not-json\n\xff\n[]\n".to_vec();
    input.extend(lines(&[
        json!({"jsonrpc":"2.0","id":null,"method":"ping"}),
        json!({"jsonrpc":"2.0","id":1.5,"method":"ping"}),
        json!({"jsonrpc":"2.0","id":3,"method":"ping","params":[]}),
        json!({"jsonrpc":"2.0","method":"tools/call","params":{"name":"winbridge_submit","arguments":{}}}),
    ]));
    let (messages, result) = exchange(&input).await;
    result.unwrap();
    assert_eq!(messages.len(), 6);
    assert_eq!(messages[0]["error"]["code"], -32700);
    assert_eq!(messages[1]["error"]["code"], -32700);
    assert!(messages[2..].iter().all(|m| m["error"]["code"] == -32600));
    let (messages, result) = exchange(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}").await;
    assert!(result.unwrap_err().contains("not dispatched"));
    assert!(messages.is_empty());
    let (messages, result) = exchange(&vec![b'x'; mcp::MAX_LINE_BYTES + 1]).await;
    assert!(result.unwrap_err().contains("exceeds"));
    assert_eq!(messages.len(), 1);
}
#[tokio::test]
async fn tool_argument_errors_are_protocol_errors_but_offline_rpc_is_a_tool_error() {
    for version in [mcp::VERSION, "2025-06-18", "2025-03-26"] {
        let input = lines(&[
            init(version),
            json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
            json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"absent"}}),
            json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"winbridge_submit","arguments":{}}}),
            json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"winbridge_info","arguments":{"method":"submit"}}}),
            json!({"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"winbridge_info","arguments":{"extra":true}}}),
            json!({"jsonrpc":"2.0","id":6,"method":"tools/list","params":{"cursor":"unknown"}}),
            json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"winbridge_info"}}),
        ]);
        let (messages, result) = exchange(&input).await;
        result.unwrap();
        assert_eq!(messages[0]["result"]["protocolVersion"], version);
        assert!(messages[1..6].iter().all(|m| m["error"]["code"] == -32602));
        let result = &messages[6]["result"];
        assert_eq!(result["isError"], true);
        assert!(result["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("Do not automatically replay"));
        assert_eq!(
            result.get("structuredContent").is_some(),
            version != "2025-03-26"
        );
    }
}
#[test]
fn catalog_is_generated_from_tagged_protocol_and_has_only_reachable_definitions() {
    let tools = mcp::tools().unwrap();
    let request =
        serde_json::to_value(schemars::schema_for!(winbridge_protocol::LocalRequest)).unwrap();
    assert_eq!(
        tools.len(),
        request["oneOf"].as_array().unwrap().len() + 12 - 4
    );
    assert!(!tools
        .iter()
        .any(|t| t["name"] == "winbridge_save_runtime_settings"
            || t["name"] == "winbridge_apply_output_cleanup"));
    for tool in &tools {
        let schema = &tool["inputSchema"];
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["additionalProperties"], false);
        assert!(schema["properties"].get("method").is_none());
        assert!(!schema["required"]
            .as_array()
            .is_some_and(|r| r.contains(&json!("method"))));
    }
    for name in [
        "winbridge_import_delta_snapshot",
        "winbridge_publish_delta",
        "winbridge_publish_resumable",
    ] {
        let delta = tools.iter().find(|t| t["name"] == name).unwrap();
        assert_eq!(delta["annotations"]["idempotentHint"], true);
        assert_eq!(delta["annotations"]["readOnlyHint"], false);
    }
    let info = tools
        .iter()
        .find(|t| t["name"] == "winbridge_info")
        .unwrap();
    assert_eq!(info["annotations"]["readOnlyHint"], true);
    assert!(info["inputSchema"].get("definitions").is_none());
    let submit = tools
        .iter()
        .find(|t| t["name"] == "winbridge_submit")
        .unwrap();
    assert_eq!(
        submit["inputSchema"]["properties"]["request"]["$ref"],
        "#/definitions/TaskSubmission"
    );
    assert!(submit["inputSchema"]["definitions"]
        .get("TaskSubmission")
        .is_some());
    assert!(submit["inputSchema"]["definitions"]
        .get("WorkflowSubmission")
        .is_none());
    assert_eq!(submit["annotations"]["openWorldHint"], true);
    assert!(serde_json::to_vec(&tools).unwrap().len() < 100_000);
    let fenced = tools
        .iter()
        .find(|tool| tool["name"] == "winbridge_invoke_fenced")
        .unwrap();
    assert_eq!(
        fenced["inputSchema"]["properties"]["requestContractVersion"]["enum"],
        json!([2])
    );
    assert!(fenced["inputSchema"]["required"]
        .as_array()
        .unwrap()
        .contains(&json!("context")));
    for branch in fenced["inputSchema"]["definitions"]["LocalRequest"]["oneOf"]
        .as_array()
        .unwrap()
    {
        assert!(!matches!(
            branch["properties"]["method"]["enum"][0].as_str(),
            Some(
                "get_runtime_settings"
                    | "save_runtime_settings"
                    | "preview_output_cleanup"
                    | "apply_output_cleanup"
                    | "controller_status"
            )
        ));
    }
}

#[tokio::test]
async fn local_maintenance_requests_are_refused_without_a_worker_session() {
    let temp = tempfile::tempdir().unwrap();
    let controller = winbridge_controller::Controller::new(config(&temp)).unwrap();
    for request in [
        winbridge_protocol::LocalRequest::GetRuntimeSettings,
        winbridge_protocol::LocalRequest::PreviewOutputCleanup {
            query: winbridge_protocol::OutputCleanupQuery {
                older_than_days: 30,
                project_id: None,
            },
        },
    ] {
        let winbridge_protocol::LocalResponse::Error { message } = controller.call(request).await
        else {
            panic!("Local maintenance must not be forwarded")
        };
        assert!(message.contains("not transmitted"));
        assert!(message.contains("local IPC"));
    }
}

#[tokio::test]
async fn duplicate_fields_are_rejected_before_dispatch_and_next_frame_survives() {
    let mut input = lines(&[
        init(mcp::VERSION),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    ]);
    for frame in [
        r#"{"jsonrpc":"2.0","id":2,"id":3,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"winbridge_submit","arguments":{"idempotencyKey":"first","idempotencyKey":"second"}}}"#,
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"winbridge_cancel","arguments":{"taskId":"first","\u0074askId":"second"}}}"#,
    ] {
        input.extend_from_slice(frame.as_bytes());
        input.push(b'\n');
    }
    input.extend(lines(&[json!({"jsonrpc":"2.0","id":6,"method":"ping"})]));
    let (messages, result) = exchange(&input).await;
    result.unwrap();
    assert_eq!(messages.len(), 5);
    for reply in &messages[1..4] {
        assert_eq!(reply["id"], Value::Null);
        assert_eq!(reply["error"]["code"], -32700);
    }
    assert_eq!(messages[4], json!({"jsonrpc":"2.0","id":6,"result":{}}));
}

#[cfg(unix)]
#[tokio::test]
async fn installed_update_mcp_uses_typed_ipc_and_reports_unknown_and_operation_errors() {
    use winbridge_protocol::{update::*, *};
    let temp = tempfile::tempdir().unwrap();
    let config = config(&temp);
    std::fs::create_dir_all(&config.state_directory).unwrap();
    let listener = tokio::net::UnixListener::bind(winbridge_controller::endpoint(&config)).unwrap();
    let server = tokio::spawn(async move {
        for case in 0..4 {
            let (mut stream, _) = listener.accept().await.unwrap();
            let bytes = winbridge_transport::read_frame(&mut stream).await.unwrap();
            let request: ControllerApiRequest = serde_json::from_slice(&bytes).unwrap();
            assert!(matches!(request.adapter_kind, ControllerAdapter::Mcp));
            let ControllerOperation::InstalledUpdate { request } = request.request else {
                panic!("Typed updater request expected");
            };
            assert_eq!(request.expected_worker_generation, "original-generation");
            assert!(
                matches!(request.command, AgentUpdateCommand::Observe { key } if key == "original-key")
            );
            let reply = match case {
                0 => AgentUpdateReply::unconfirmed("Lost ACK; observe the same key".into()),
                1 => AgentUpdateReply::rejected("Installation policy disabled".into()),
                _ => AgentUpdateReply {
                    management_version: 1,
                    outcome: AgentUpdateOutcome::Responded,
                    context: Some(request.context),
                    worker_generation: Some("successor-generation".into()),
                    installation: None,
                    operation: Some(ManagedUpdateView {
                        key: "original-key".into(),
                        phase: ManagedUpdatePhase::Historical,
                        update: None,
                        coordinator: None,
                        elapsed_ms: 0,
                        error: (case == 2).then(|| "New worker confirmation still unknown".into()),
                    }),
                    error: None,
                },
            };
            let response = ControllerApiResponse {
                controller_contract_version: 1,
                result: ControllerApiResult::InstalledUpdate {
                    reply: Box::new(reply),
                },
            };
            winbridge_transport::write_frame(&mut stream, &serde_json::to_vec(&response).unwrap())
                .await
                .unwrap();
        }
    });
    let mut messages = vec![
        init(mcp::VERSION),
        json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
    ];
    for id in 2..6 {
        messages.push(json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{
            "name":"winbridge_installed_update","arguments":{"managementVersion":1,
                "context":{"instanceId":"mcp-test","journalIncarnation":"original-journal"},
                "expectedWorkerGeneration":"original-generation","command":{"kind":"observe","key":"original-key"}}
        }}));
    }
    let mut output = Vec::new();
    mcp::run(config, lines(&messages).as_slice(), &mut output)
        .await
        .unwrap();
    server.await.unwrap();
    let replies: Vec<Value> = std::str::from_utf8(&output)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(replies.len(), 5);
    for (index, reply) in replies[1..].iter().enumerate() {
        assert_eq!(reply["result"]["isError"], index < 3);
        assert_eq!(
            reply["result"]["structuredContent"]["result"]["kind"],
            "installed_update"
        );
    }
}
