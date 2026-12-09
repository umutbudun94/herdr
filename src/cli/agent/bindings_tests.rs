use super::bindings::{self, Operation};
use crate::api::schema::{Method, Request};
use crate::cli::projection::{self, ParseError};

fn parse(args: &[&str]) -> Result<Operation, ParseError> {
    projection::parse(
        super::command(),
        &args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>(),
        bindings::from_matches,
    )
}

fn params(args: &[&str]) -> serde_json::Value {
    let method = match parse(args).unwrap() {
        Operation::Get(params) => Method::AgentGet(params),
        Operation::Focus(params) => Method::AgentFocus(params),
        Operation::Read(params) => Method::AgentRead(params),
        Operation::SendKeys(params) => Method::AgentSendKeys(params),
        Operation::Rename(params) => Method::AgentRename(params),
        Operation::Wait(params) => Method::AgentWait(params),
        Operation::Prompt(params) => Method::AgentPrompt(params),
        Operation::Start(params) => Method::AgentStart(params),
        _ => panic!("expected API params"),
    };
    serde_json::to_value(Request {
        id: "test".into(),
        method,
    })
    .unwrap()["params"]
        .clone()
}

#[test]
fn agent_projection_defaults_and_ordered_read_policy() {
    for (args, expected) in [
        (
            vec!["read", "opaque"],
            serde_json::json!({"target":"opaque", "source":"recent", "format":"text", "strip_ansi":true}),
        ),
        (
            vec!["read", "opaque", "--format", "ansi"],
            serde_json::json!({"target":"opaque", "source":"recent", "format":"ansi", "strip_ansi":false}),
        ),
        (
            vec!["read", "opaque", "--ansi", "--format", "text"],
            serde_json::json!({"target":"opaque", "source":"recent", "format":"text", "strip_ansi":true}),
        ),
        (
            vec!["read", "opaque", "--format", "text", "--ansi"],
            serde_json::json!({"target":"opaque", "source":"recent", "format":"ansi", "strip_ansi":false}),
        ),
        (
            vec!["read", "opaque", "--source=recent_unwrapped", "--lines=0"],
            serde_json::json!({"target":"opaque", "source":"recent_unwrapped", "lines":0, "format":"text", "strip_ansi":true}),
        ),
    ] {
        assert_eq!(params(&args), expected, "{args:?}");
    }
    assert_eq!(
        params(&["read", "--format=ansi", "opaque"]),
        serde_json::json!({"target":"opaque", "source":"recent", "format":"ansi", "strip_ansi":false})
    );
    assert_eq!(
        params(&["wait", "opaque"]),
        serde_json::json!({"target":"opaque"})
    );
}

#[test]
fn agent_projection_nested_wait_omission_and_repeated_statuses() {
    for text in ["--wait", "--until", "--timeout", "--help", ""] {
        assert_eq!(
            params(&["prompt", "opaque", text]),
            serde_json::json!({"target":"opaque", "text":text})
        );
        assert_eq!(
            params(&["prompt", "opaque", text, "--wait"]),
            serde_json::json!({"target":"opaque", "text":text, "wait":{}})
        );
    }
    assert_eq!(
        params(&["prompt", "opaque", "exact text"]),
        serde_json::json!({"target":"opaque", "text":"exact text"})
    );
    assert_eq!(
        params(&["prompt", "opaque", "exact text", "--wait"]),
        serde_json::json!({"target":"opaque", "text":"exact text", "wait":{}})
    );
    assert_eq!(
        params(&[
            "prompt",
            "opaque",
            "exact text",
            "--until",
            "idle",
            "--until",
            "idle",
            "--until",
            "blocked",
            "--timeout=0",
            "--wait"
        ]),
        serde_json::json!({"target":"opaque", "text":"exact text", "wait":{"until":["idle","idle","blocked"], "timeout_ms":0}})
    );
    assert_eq!(
        params(&[
            "wait",
            "opaque",
            "--until",
            "done",
            "--until",
            "done",
            "--timeout",
            "10",
            "--timeout",
            "0"
        ]),
        serde_json::json!({"target":"opaque", "until":["done","done"], "timeout_ms":0})
    );
}

#[test]
fn agent_projection_raw_vectors_and_start_defaults() {
    assert_eq!(
        params(&["send-keys", "opaque", "esc", "--literal", "two words", ""]),
        serde_json::json!({"target":"opaque", "keys":["esc","--literal","two words",""]})
    );
    assert_eq!(
        params(&["start", "name", "--kind", "codex", "--pane", "1"]),
        serde_json::json!({"name":"name", "kind":"codex", "pane_id":"1"})
    );
    assert_eq!(
        params(&["start", "name", "--kind=claude-code", "--pane=1"]),
        serde_json::json!({"name":"name", "kind":"claude-code", "pane_id":"1"})
    );
    assert_eq!(
        params(&[
            "start",
            "name",
            "--kind=codex",
            "--pane=1",
            "--timeout=0",
            "--",
            "--help",
            "two words",
            "",
            "--"
        ]),
        serde_json::json!({"name":"name", "kind":"codex", "pane_id":"1", "timeout_ms":0, "args":["--help","two words","","--"]})
    );
}

#[test]
fn agent_projection_rename_and_local_adapters() {
    assert_eq!(
        params(&["rename", "opaque", "name"]),
        serde_json::json!({"target":"opaque", "name":"name"})
    );
    assert_eq!(
        params(&["rename", "opaque", "--clear"]),
        serde_json::json!({"target":"opaque"})
    );
    let Operation::Attach(params) = parse(&["attach", "opaque", "--takeover"]).unwrap() else {
        panic!("attach")
    };
    assert_eq!(params.target, "opaque");
    assert!(params.takeover);
    let Operation::Explain(params) = parse(&[
        "explain",
        "--file",
        "file",
        "--agent",
        "codex",
        "--json",
        "--format=text",
        "-v",
    ])
    .unwrap() else {
        panic!("explain")
    };
    assert_eq!(params.file.as_deref(), Some("file"));
    assert_eq!(params.agent.as_deref(), Some("codex"));
    assert!(!params.json);
    assert!(params.verbose);
}

#[test]
fn agent_projection_clap_relations_and_help_before_transport() {
    super::command().debug_assert();
    for args in [
        vec!["get"],
        vec!["rename", "opaque"],
        vec!["rename", "opaque", "name", "--clear"],
        vec!["prompt", "opaque", "text", "--until=idle"],
        vec!["prompt", "opaque", "text", "--timeout=0"],
        vec!["wait", "opaque", "--timeout=bad"],
        vec!["wait", "opaque", "--until=invalid"],
        vec!["start", "name", "--kind=codex"],
        vec!["explain", "--file=file"],
        vec!["explain", "opaque", "--agent=codex"],
    ] {
        assert!(
            matches!(parse(&args), Err(ParseError::Clap(error)) if error.exit_code() == 2),
            "{args:?}"
        );
    }
    for leaf in super::command().get_subcommands() {
        assert!(
            matches!(parse(&[leaf.get_name(), "--help"]), Err(ParseError::Clap(error)) if error.exit_code() == 0),
            "{}",
            leaf.get_name()
        );
    }
}

#[test]
fn agent_prompt_skips_leading_end_of_options_marker() {
    // refs #6344: `--` before the positionals must never become the target.
    assert_eq!(
        params(&["prompt", "--", "opaque", "hi"]),
        params(&["prompt", "opaque", "hi"])
    );
    assert_eq!(
        params(&["prompt", "--", "opaque", "--help"]),
        serde_json::json!({"target":"opaque", "text":"--help"})
    );
    assert_eq!(
        params(&["prompt", "--", "opaque", "hi"]),
        serde_json::json!({"target":"opaque", "text":"hi"})
    );
}

fn agent(status: &str) -> serde_json::Value {
    serde_json::json!({"terminal_id": "t", "agent_status": status})
}

fn list_response(statuses: &[&str]) -> serde_json::Value {
    let agents: Vec<_> = statuses.iter().map(|status| agent(status)).collect();
    serde_json::json!({"id": "cli:agent:list", "result": {"type": "agent_list", "agents": agents}})
}

#[test]
fn agent_list_status_filter_parses_and_keeps_matching_agents() {
    use crate::api::schema::AgentStatus;

    let Operation::List(list) = parse(&["list"]).unwrap() else {
        panic!("expected list");
    };
    assert!(list.statuses.is_empty());
    let Operation::List(list) =
        parse(&["list", "--status", "blocked", "--status=working"]).unwrap()
    else {
        panic!("expected list");
    };
    assert_eq!(list.statuses, [AgentStatus::Blocked, AgentStatus::Working]);
    assert!(parse(&["list", "--status", "busy"]).is_err());

    let mut response = list_response(&["idle", "blocked", "working", "done"]);
    super::retain_agents_with_status(&mut response, &list.statuses);
    assert_eq!(response, list_response(&["blocked", "working"]));

    let mut unfiltered = list_response(&["idle", "done"]);
    super::retain_agents_with_status(&mut unfiltered, &[]);
    assert_eq!(unfiltered, list_response(&["idle", "done"]));
}

#[test]
fn agent_summary_counts_states_with_blocked_first() {
    let Operation::Summary(summary) = parse(&["summary", "--json"]).unwrap() else {
        panic!("expected summary");
    };
    assert!(summary.json);

    let response = list_response(&["idle", "working", "blocked", "working", "done"]);
    let agents = super::listed_agents(&response);
    assert_eq!(
        super::summary_line(agents),
        "1 blocked · 2 working · 1 done · 1 idle"
    );
    assert_eq!(
        super::summary_json(agents),
        serde_json::json!({"total": 5, "blocked": 1, "working": 2, "done": 1, "idle": 1, "unknown": 0})
    );
    assert_eq!(
        super::summary_line(super::listed_agents(&list_response(&[]))),
        "no agents"
    );
}

#[test]
fn agent_wait_all_needs_every_agent_settled() {
    use crate::api::schema::AgentStatus;

    let Operation::WaitAll(wait) =
        parse(&["wait-all", "--until", "idle", "--timeout", "500"]).unwrap()
    else {
        panic!("expected wait-all");
    };
    assert_eq!(wait.until, [AgentStatus::Idle]);
    assert_eq!(wait.timeout, Some(500));
    assert!(parse(&["wait-all", "--timeout", "soon"]).is_err());

    let settled = super::WAIT_ALL_DEFAULT_STATES;
    let busy = list_response(&["idle", "working"]);
    assert!(!super::every_agent_settled(
        super::listed_agents(&busy),
        &settled
    ));
    let ready = list_response(&["idle", "done", "blocked"]);
    assert!(super::every_agent_settled(
        super::listed_agents(&ready),
        &settled
    ));
    assert!(!super::every_agent_settled(
        super::listed_agents(&ready),
        &[AgentStatus::Idle]
    ));
    assert!(super::every_agent_settled(
        super::listed_agents(&list_response(&[])),
        &settled
    ));
}

#[test]
fn agent_check_manifest_reports_valid_and_rejects_broken_manifests() {
    let Operation::CheckManifest(check) =
        parse(&["check-manifest", "claude.toml", "--json"]).unwrap()
    else {
        panic!("expected check-manifest");
    };
    assert_eq!(check.path, "claude.toml");
    assert!(check.json);
    assert!(parse(&["check-manifest"]).is_err());

    let bundled = include_str!("../../detect/manifests/claude.toml");
    let report = crate::detect::manifest::check_manifest(bundled).unwrap();
    assert_eq!(report.agent, Some("claude"));
    assert!(report.rules > 0);
    assert!(report.version.is_some());
    assert!(report.warnings.is_empty());
    assert!(report
        .install_path
        .as_ref()
        .is_some_and(|path| path.ends_with("agent-detection/claude.toml")));
    let text = super::manifest_check_text(&report);
    assert!(text.starts_with("ok: claude manifest, "), "{text}");
    assert_eq!(super::manifest_check_json(&report)["ok"], true);

    let renamed = bundled
        .replacen("id = \"claude\"\n", "id = \"not-an-agent\"\n", 1)
        .replacen("aliases = [\"claude-code\"]\n", "", 1);
    let unknown = crate::detect::manifest::check_manifest(&renamed).unwrap();
    assert_eq!(unknown.agent, None);
    assert_eq!(unknown.install_path, None);
    assert_eq!(unknown.warnings.len(), 1);

    assert!(crate::detect::manifest::check_manifest("id = \"claude\"\nbogus = 1\n").is_err());
    assert!(crate::detect::manifest::check_manifest("id = ").is_err());
}

#[test]
fn agent_suggest_rule_parses_with_blocked_default() {
    let Operation::SuggestRule(params) =
        parse(&["suggest-rule", "--file", "screen.txt", "--agent", "cursor"]).unwrap()
    else {
        panic!("expected suggest-rule");
    };
    assert_eq!(params.file, "screen.txt");
    assert_eq!(params.agent, "cursor");
    assert_eq!(params.state, "blocked");
    assert_eq!(params.id, None);
    let Operation::SuggestRule(params) = parse(&[
        "suggest-rule",
        "--file",
        "s.txt",
        "--agent",
        "claude",
        "--state",
        "idle",
        "--id",
        "x",
        "--json",
    ])
    .unwrap() else {
        panic!("expected suggest-rule");
    };
    assert_eq!(
        (params.state, params.id.as_deref(), params.json),
        ("idle", Some("x"), true)
    );
    assert!(parse(&[
        "suggest-rule",
        "--file",
        "s.txt",
        "--agent",
        "claude",
        "--state",
        "done"
    ])
    .is_err());
    assert!(parse(&["suggest-rule", "--agent", "claude"]).is_err());
}

#[test]
fn agent_suggest_rule_drafts_a_rule_that_matches_the_screen() {
    let screen = "Build finished in 12s\n\
                  ╭──────────────────────────────────────╮\n\
                  │ Connect to the remote sandbox?       │\n\
                  │ Press Enter to connect, Esc to skip  │\n\
                  ╰──────────────────────────────────────╯\n\
                  esc to interrupt · 14s · 2.1k tokens\n";
    let suggestion =
        crate::detect::manifest::suggest_rule("cursor", screen, "blocked", "remote_sandbox_prompt")
            .unwrap();
    assert_eq!(suggestion.agent, "cursor");
    assert_eq!(
        suggestion.phrases,
        [
            "connect to the remote sandbox",
            "press enter to connect, esc to skip"
        ]
    );
    assert!(suggestion.verified, "{}", suggestion.toml);
    assert!(
        suggestion.toml.contains("state = \"blocked\""),
        "{}",
        suggestion.toml
    );
    assert!(
        suggestion.toml.contains("visible_blocker = true"),
        "{}",
        suggestion.toml
    );
    if let Some(rule) = &suggestion.current_rule {
        assert!(suggestion.priority >= rule.priority, "{}", suggestion.toml);
    }

    // The draft is a complete, valid rule: appended to the bundled manifest it detects the screen.
    let bundled = include_str!("../../detect/manifests/cursor.toml");
    let combined = format!("{bundled}\n{}", suggestion.toml);
    assert!(crate::detect::manifest::check_manifest(&combined).is_ok());

    let text = super::rule_suggestion_text(&suggestion);
    assert!(text.contains("matches this screen"), "{text}");
    let json = super::rule_suggestion_json(&suggestion);
    assert_eq!(json["verified"], true);
    assert_eq!(json["rule"], suggestion.toml);
}

#[test]
fn agent_suggest_rule_rejects_screens_without_distinctive_text() {
    let noise = "────────────\n12:34:56\n> \n";
    assert!(crate::detect::manifest::suggest_rule("cursor", noise, "blocked", "r").is_err());
    assert!(crate::detect::manifest::suggest_rule(
        "not-an-agent",
        "Allow this action?",
        "blocked",
        "r"
    )
    .is_err());
}

fn pane(status: &str, kind: &str, name: &str, pane_id: &str) -> serde_json::Value {
    serde_json::json!({
        "terminal_id": format!("term-{pane_id}"),
        "display_agent": kind,
        "name": name,
        "agent_status": status,
        "pane_id": pane_id,
        "focused": pane_id == "p2",
    })
}

#[test]
fn agent_top_lists_agents_that_need_you_first() {
    let Operation::Top(top) = parse(&["top"]).unwrap() else {
        panic!("expected top");
    };
    assert!(!top.once);
    assert_eq!(top.interval, 1000);
    let Operation::Top(top) = parse(&["top", "--once", "--interval", "250"]).unwrap() else {
        panic!("expected top");
    };
    assert!(top.once);
    assert_eq!(top.interval, 250);
    assert!(parse(&["top", "--interval", "10"]).is_err());

    let agents = [
        pane("idle", "codex", "docs", "p1"),
        pane("working", "claude", "api refactor", "p2"),
        pane(
            "blocked",
            "cursor",
            "a very long agent name that does not fit",
            "p3",
        ),
    ];
    let frame = super::top_frame(&agents);
    let lines: Vec<&str> = frame.lines().collect();
    assert_eq!(lines[0], "herdr agents · 1 blocked · 1 working · 1 idle");
    assert!(lines[2].starts_with("STATE"), "{frame}");
    assert!(lines[3].starts_with("blocked   cursor"), "{frame}");
    assert!(lines[3].contains("a very long agent name …"), "{frame}");
    assert!(lines[4].starts_with("working   claude"), "{frame}");
    assert!(lines[4].ends_with("p2 *"), "{frame}");
    assert!(lines[5].starts_with("idle      codex"), "{frame}");
    assert_eq!(super::top_frame(&[]), "herdr agents · no agents");
}

fn racer(target: &str) -> super::Racer {
    super::Racer {
        target: target.to_owned(),
        terminal_id: format!("term-{target}"),
        agent: "claude".to_owned(),
        seen_working: false,
        head_start: std::time::Duration::ZERO,
        finish: None,
    }
}

fn snapshot(statuses: &[(&str, &str)]) -> Vec<serde_json::Value> {
    statuses
        .iter()
        .map(|(target, status)| serde_json::json!({"terminal_id": format!("term-{target}"), "agent_status": status}))
        .collect()
}

#[test]
fn agent_race_parses_targets_and_prompt() {
    let Operation::Race(race) = parse(&[
        "race",
        "a",
        "b",
        "c",
        "--prompt",
        "write tests",
        "--timeout",
        "60000",
    ])
    .unwrap() else {
        panic!("expected race");
    };
    assert_eq!(race.targets, ["a", "b", "c"]);
    assert_eq!(race.prompt, "write tests");
    assert_eq!(race.timeout, Some(60000));
    assert!(parse(&["race", "only-one", "--prompt", "x"]).is_err());
    assert!(parse(&["race", "a", "b"]).is_err());
}

#[test]
fn agent_race_ranks_finishers_and_reports_blocked_agents() {
    use std::time::Duration;

    let mut racers = [racer("slow"), racer("fast"), racer("stuck"), racer("late")];
    // Right after the prompt every agent still reports its old idle or done state.
    super::observe_race(
        &mut racers,
        &snapshot(&[
            ("slow", "done"),
            ("fast", "idle"),
            ("stuck", "idle"),
            ("late", "idle"),
        ]),
        Duration::from_millis(250),
    );
    assert!(racers.iter().all(|racer| racer.finish.is_none()));
    super::observe_race(
        &mut racers,
        &snapshot(&[
            ("slow", "working"),
            ("fast", "working"),
            ("stuck", "working"),
            ("late", "working"),
        ]),
        Duration::from_secs(1),
    );
    super::observe_race(
        &mut racers,
        &snapshot(&[
            ("slow", "working"),
            ("fast", "done"),
            ("stuck", "blocked"),
            ("late", "working"),
        ]),
        Duration::from_secs(3),
    );
    super::observe_race(
        &mut racers,
        &snapshot(&[
            ("slow", "idle"),
            ("fast", "done"),
            ("stuck", "blocked"),
            ("late", "working"),
        ]),
        Duration::from_secs(8),
    );

    let results = super::race_results(&racers);
    let summary: Vec<_> = results
        .iter()
        .map(|result| {
            (
                result["target"].as_str().unwrap(),
                result["outcome"].as_str().unwrap(),
                result["rank"].as_u64(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("fast", "done", Some(1)),
            ("slow", "done", Some(2)),
            ("stuck", "blocked", None),
            ("late", "timeout", None),
        ]
    );
    assert_eq!(results[0]["seconds"], 3.0);

    let table = super::race_table("write tests", &results);
    assert!(table.starts_with("race: write tests"), "{table}");
    assert!(table.contains("winner"), "{table}");
    assert!(table.contains("needs you"), "{table}");
}

#[test]
fn agent_race_counts_quick_finishers_after_the_grace_period() {
    use std::time::Duration;

    let mut racers = [racer("quick")];
    super::observe_race(
        &mut racers,
        &snapshot(&[("quick", "done")]),
        Duration::from_secs(2),
    );
    assert!(racers[0].finish.is_none());
    super::observe_race(
        &mut racers,
        &snapshot(&[("quick", "done")]),
        Duration::from_secs(6),
    );
    assert_eq!(racers[0].finish, Some((Duration::from_secs(6), "done")));

    let mut gone = [racer("closed")];
    super::observe_race(&mut gone, &snapshot(&[]), Duration::from_secs(1));
    assert_eq!(gone[0].finish, Some((Duration::from_secs(1), "gone")));
}

#[test]
fn agent_eval_parses_dir_agent_and_json() {
    let Operation::Eval(params) = parse(&["eval", "corpus", "--agent", "devin"]).unwrap() else {
        panic!("expected eval");
    };
    assert_eq!(params.dir, "corpus");
    assert_eq!(params.agent, "devin");
    assert!(!params.json);
    let Operation::Eval(params) = parse(&["eval", "corpus", "--agent", "devin", "--json"]).unwrap()
    else {
        panic!("expected eval");
    };
    assert!(params.json);
    assert!(parse(&["eval", "corpus"]).is_err());
}

fn eval_cases() -> Vec<crate::detect::manifest::EvalCase> {
    use crate::detect::{manifest::EvalCase, manifest::MatchedRule, AgentState};
    let case = |screen: &str, expected, detected, rule: Option<MatchedRule>| EvalCase {
        screen: screen.to_owned(),
        expected,
        detected,
        rule,
    };
    vec![
        case("idle/done.txt", AgentState::Idle, AgentState::Idle, None),
        case(
            "blocked/trust.txt",
            AgentState::Blocked,
            AgentState::Idle,
            Some(MatchedRule {
                id: "live_prompt_footer".to_owned(),
                priority: 100,
                region: "bottom_non_empty_lines(6)".to_owned(),
                state: AgentState::Idle,
            }),
        ),
        case(
            "blocked/question.txt",
            AgentState::Blocked,
            AgentState::Blocked,
            None,
        ),
    ]
}

#[test]
fn agent_eval_report_shows_matrix_scores_and_misclassified_rule() {
    let text = super::eval_report_text("devin", &eval_cases());
    assert!(
        text.starts_with("agent: devin · 3 screens · accuracy 66.7% (2/3)\n"),
        "{text}"
    );
    for line in [
        "expected \\ detected      idle  blocked",
        "idle                        1        0",
        "blocked                     1        1",
        "state       precision   recall  screens",
        "idle            50.0%   100.0%        1",
        "blocked        100.0%    50.0%        2",
        "  blocked/trust.txt: expected blocked, detected idle (rule live_prompt_footer, priority 100)",
    ] {
        assert!(text.lines().any(|candidate| candidate == line), "missing {line:?} in\n{text}");
    }
    assert!(!text.contains("every screen matches"));
}

#[test]
fn agent_eval_json_reports_accuracy_matrix_and_misclassified() {
    let json = super::eval_report_json("devin", &eval_cases());
    assert_eq!(json["ok"], false);
    assert_eq!(json["screens"], 3);
    assert_eq!(json["correct"], 2);
    assert_eq!(json["matrix"]["blocked"]["idle"], 1);
    assert_eq!(json["matrix"]["blocked"]["blocked"], 1);
    assert_eq!(json["states"][0]["state"], "idle");
    assert_eq!(json["states"][0]["precision"], 0.5);
    assert_eq!(json["misclassified"][0]["screen"], "blocked/trust.txt");
    assert_eq!(json["misclassified"][0]["rule"], "live_prompt_footer");
}

#[test]
fn agent_eval_report_says_so_when_every_screen_matches() {
    let cases: Vec<_> = eval_cases()
        .into_iter()
        .filter(|case| case.expected == case.detected)
        .collect();
    let text = super::eval_report_text("devin", &cases);
    assert!(text.contains("accuracy 100.0% (2/2)"));
    assert!(text.ends_with("every screen matches its folder"));
    assert_eq!(super::eval_report_json("devin", &cases)["ok"], true);
}

#[test]
fn agent_race_times_each_racer_from_its_own_prompt() {
    use std::time::Duration;

    // b's prompt was accepted 2s after a's, so finishing in the same snapshot makes b faster.
    let mut racers = [racer("a"), racer("b")];
    racers[1].head_start = Duration::from_secs(2);
    super::observe_race(
        &mut racers,
        &snapshot(&[("a", "working"), ("b", "working")]),
        Duration::from_secs(3),
    );
    super::observe_race(
        &mut racers,
        &snapshot(&[("a", "done"), ("b", "done")]),
        Duration::from_secs(5),
    );
    assert_eq!(racers[0].finish, Some((Duration::from_secs(5), "done")));
    assert_eq!(racers[1].finish, Some((Duration::from_secs(3), "done")));
    let results = super::race_results(&racers);
    assert_eq!(results[0]["target"], "b");
}
