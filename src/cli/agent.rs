use std::time::{Duration, Instant};

use crate::api::schema::{
    AgentPromptParams, AgentReadParams, AgentRenameParams, AgentSendKeysParams, AgentStartParams,
    AgentStatus, AgentTarget, AgentWaitParams, EmptyParams, ErrorBody, ErrorResponse, Method,
    PaneProcessInfoParams, PaneTarget, Request,
};

const AGENT_START_POLL_INTERVAL: Duration = Duration::from_millis(100);
const PANE_SHELL_READINESS_RETRY_TIMEOUT: Duration = Duration::from_secs(2);

pub(crate) mod bindings;
#[cfg(test)]
mod bindings_tests;

pub(crate) fn command() -> clap::Command {
    bindings::command()
}

pub(super) fn run_agent_command(args: &[String]) -> std::io::Result<i32> {
    use super::projection::ParseError;
    use bindings::Operation;

    // `explain` and `wait` historically treat a bare `help` operand after the target as help.
    let help_args;
    let args = match args.first().map(String::as_str) {
        Some(leaf @ ("explain" | "wait")) => {
            let operands = super::projection::operands(&command(), args);
            let skip = usize::from(leaf == "wait");
            if operands.iter().skip(skip).any(|operand| *operand == "help") {
                help_args = [leaf.to_owned(), "--help".to_owned()];
                &help_args[..]
            } else {
                args
            }
        }
        _ => args,
    };
    let operation = match super::projection::parse(
        command().bin_name("herdr agent"),
        args,
        bindings::from_matches,
    ) {
        Ok(operation) => operation,
        Err(ParseError::Clap(error)) => return super::print_clap_error(&error),
        Err(ParseError::Usage(message)) => {
            eprintln!("{message}");
            return Ok(2);
        }
        Err(ParseError::Io(error)) => return Err(error),
    };
    match operation {
        Operation::List(params) => agent_list(params),
        Operation::Summary(params) => agent_summary(params),
        Operation::WaitAll(params) => agent_wait_all(params),
        Operation::CheckManifest(params) => agent_check_manifest(params),
        Operation::SuggestRule(params) => agent_suggest_rule(params),
        Operation::Eval(params) => agent_eval(params),
        Operation::Top(params) => agent_top(params),
        Operation::Race(params) => agent_race(params),
        Operation::Get(params) => agent_get(params),
        Operation::Focus(params) => agent_focus(params),
        Operation::Read(params) => agent_read(params),
        Operation::SendKeys(params) => agent_send_keys(params),
        Operation::Rename(params) => agent_rename(params),
        Operation::Wait(params) => agent_wait(params),
        Operation::Prompt(params) => agent_prompt(params),
        Operation::Start(params) => agent_start(params),
        Operation::Attach(params) => agent_attach(params),
        Operation::Explain(params) => agent_explain(params),
    }
}

fn agent_explain(params: bindings::Explain) -> std::io::Result<i32> {
    let bindings::Explain {
        file,
        agent,
        json,
        verbose,
        target,
    } = params;

    let explain = if let Some(path) = file {
        if target.is_some() {
            eprintln!("usage: herdr agent explain --file PATH --agent LABEL [--json]");
            return Ok(2);
        }
        let Some(agent_label) = agent else {
            eprintln!("herdr agent explain --file requires --agent LABEL");
            return Ok(2);
        };
        let content = match std::fs::read_to_string(&path) {
            Ok(content) => content,
            Err(err) => {
                let response = ErrorResponse {
                    id: "cli:agent:explain".into(),
                    error: ErrorBody {
                        code: "agent_explain_file_read_failed".into(),
                        message: format!("failed to read agent explain file {path}: {err}"),
                    },
                };
                let response = serde_json::to_string(&response).map_err(std::io::Error::other)?;
                eprintln!("{response}");
                return Ok(1);
            }
        };
        crate::detect::manifest::explain_to_json_value(&crate::detect::manifest::explain_for_label(
            &agent_label,
            &content,
        ))
    } else {
        let Some(target) = target else {
            eprintln!("usage: herdr agent explain <target> [--json]");
            eprintln!("usage: herdr agent explain --file PATH --agent LABEL [--json]");
            return Ok(2);
        };
        if agent.is_some() {
            eprintln!("--agent is only valid with --file");
            return Ok(2);
        }

        let response = super::send_request(&Request {
            id: "cli:agent:explain".into(),
            method: Method::AgentExplain(AgentTarget {
                target: target.to_owned(),
            }),
        })?;
        if response.get("error").is_some() {
            eprintln!("{}", serde_json::to_string(&response).unwrap());
            return Ok(1);
        }
        response["result"]["explain"].clone()
    };

    if json {
        println!("{explain}");
    } else {
        print_agent_explain_text(&explain, verbose);
    }
    Ok(0)
}

fn print_agent_explain_text(explain: &serde_json::Value, verbose: bool) {
    println!("agent: {}", explain["agent"].as_str().unwrap_or("unknown"));
    println!("state: {}", explain["state"].as_str().unwrap_or("unknown"));
    println!(
        "manifest: {} {}",
        explain["manifest_source"].as_str().unwrap_or("none"),
        explain["manifest_version"].as_str().unwrap_or("unknown")
    );
    if let Some(rule) = explain["matched_rule"].as_object() {
        let rule_id = rule
            .get("id")
            .and_then(|value| value.as_str())
            .unwrap_or("-");
        println!(
            "rule: {} (region={} priority={})",
            rule_id,
            rule.get("region")
                .and_then(|value| value.as_str())
                .unwrap_or("-"),
            rule.get("priority")
                .and_then(|value| value.as_i64())
                .unwrap_or(0),
        );
        if let Some(preview) = matched_rule_region_preview(explain, rule_id) {
            println!("evidence: {preview:?}");
        }
    } else {
        println!("rule: none");
    }
    if let Some(reason) = explain["fallback_reason"].as_str() {
        println!("fallback_reason: {reason}");
    }
    if let Some(reason) = explain["screen_detection_skip_reason"].as_str() {
        println!("screen_detection_skip_reason: {reason}");
    }
    if let Some(reason) = explain["skipped_update_reason"].as_str() {
        println!("skipped_update_reason: {reason}");
    }
    if let Some(warning) = explain["warning"].as_str() {
        println!("warning: {warning}");
    }

    if !verbose {
        return;
    }

    println!(
        "visible: idle={} blocker={} working={}",
        explain["visible_idle"].as_bool().unwrap_or(false),
        explain["visible_blocker"].as_bool().unwrap_or(false),
        explain["visible_working"].as_bool().unwrap_or(false)
    );
    println!(
        "cached_remote_version: {}",
        explain["cached_remote_version"].as_str().unwrap_or("none")
    );
    println!(
        "local_override_shadowing_remote: {}",
        explain["local_override_shadowing_remote"]
            .as_bool()
            .unwrap_or(false)
    );
    if let Some(status) = explain["remote_update_status"].as_str() {
        println!("remote_update_status: {status}");
    }
    if let Some(error) = explain["remote_update_error"].as_str() {
        println!("remote_update_error: {error}");
    }
    if let Some(evaluated_rules) = explain["evaluated_rules"]
        .as_array()
        .filter(|rules| !rules.is_empty())
    {
        println!("evaluated_rules:");
        for rule in evaluated_rules {
            println!(
                "  {} {} priority={} region={} state={}",
                if rule["matched"].as_bool().unwrap_or(false) {
                    "✓"
                } else {
                    "✗"
                },
                rule["id"].as_str().unwrap_or("-"),
                rule["priority"].as_i64().unwrap_or(0),
                rule["region"].as_str().unwrap_or("-"),
                rule["state"].as_str().unwrap_or("unknown")
            );
            let evidence = &rule["evidence"];
            println!(
                "    matchers: contains={:?} regex={:?} line_regex={:?} all={} any={} not={}",
                evidence["contains"],
                evidence["regex"],
                evidence["line_regex"],
                evidence["all_count"].as_u64().unwrap_or(0),
                evidence["any_count"].as_u64().unwrap_or(0),
                evidence["not_count"].as_u64().unwrap_or(0)
            );
            println!(
                "    region: bytes={} preview={:?}",
                evidence["region_bytes"].as_u64().unwrap_or(0),
                evidence["region_preview"].as_str().unwrap_or("")
            );
        }
    }
}

fn matched_rule_region_preview<'a>(
    explain: &'a serde_json::Value,
    rule_id: &str,
) -> Option<&'a str> {
    explain["evaluated_rules"]
        .as_array()?
        .iter()
        .find(|rule| rule["id"].as_str() == Some(rule_id))?["evidence"]["region_preview"]
        .as_str()
        .filter(|preview| !preview.is_empty())
}

fn agent_start(params: AgentStartParams) -> std::io::Result<i32> {
    let AgentStartParams {
        name,
        kind,
        pane_id,
        args: agent_args,
        timeout_ms,
    } = params;
    let Some(expected_kind) = crate::detect::parse_agent_label(&kind) else {
        eprintln!("unsupported interactive agent kind: {kind}");
        return Ok(2);
    };
    let expected_kind = crate::detect::agent_label(expected_kind).to_string();
    let timeout = Duration::from_millis(timeout_ms.unwrap_or(30_000));
    let retryable_timeout = timeout > crate::app::AGENT_START_SETTLE_DELAY
        && timeout <= crate::app::MAX_AGENT_START_TIMEOUT;
    let pinned_terminal_id = pane_terminal_id(&pane_id)?;
    let mut retry_deadline = None;
    let mut previous_busy_response = None;
    let mut response = loop {
        if let Some(previous_busy_response) = previous_busy_response.as_ref() {
            let retry_expired = retry_deadline.is_some_and(|deadline| Instant::now() >= deadline);
            if retry_expired
                || pane_terminal_id(&pane_id)? != pinned_terminal_id
                || !pane_shell_is_initializing(&pane_id)?
            {
                return super::print_response(previous_busy_response);
            }
        }

        let response = super::send_request(&Request {
            id: "cli:agent:start".into(),
            method: Method::AgentStart(AgentStartParams {
                name: name.clone(),
                kind: kind.clone(),
                pane_id: pane_id.clone(),
                args: agent_args.clone(),
                timeout_ms,
            }),
        })?;
        if response.get("error").is_none() {
            break response;
        }
        if response["error"]["code"].as_str() != Some("agent_pane_busy")
            || !retryable_timeout
            || pinned_terminal_id.is_none()
            || pane_terminal_id(&pane_id)? != pinned_terminal_id
            || !pane_shell_is_initializing(&pane_id)?
        {
            return super::print_response(&response);
        }

        let deadline = *retry_deadline
            .get_or_insert_with(|| Instant::now() + PANE_SHELL_READINESS_RETRY_TIMEOUT);
        previous_busy_response = Some(response);
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            if let Some(previous_busy_response) = previous_busy_response.as_ref() {
                return super::print_response(previous_busy_response);
            }
        }
        std::thread::sleep(AGENT_START_POLL_INTERVAL.min(remaining));
    };

    let Some(expected_terminal_id) = response["result"]["agent"]["terminal_id"].as_str() else {
        return super::print_response(&cli_agent_error(
            "cli:agent:start",
            "agent_start_failed",
            "agent start response did not include terminal_id",
        ));
    };
    if pinned_terminal_id
        .as_deref()
        .is_some_and(|pinned| pinned != expected_terminal_id)
    {
        return super::print_response(&agent_name_lost_error("cli:agent:start", &name));
    }
    let waited = wait_for_named_agent(
        &name,
        &pane_id,
        timeout,
        &expected_kind,
        expected_terminal_id,
    );
    match waited {
        Ok(Ok(agent)) => {
            response["result"]["agent"] = agent;
            super::print_response(&response)
        }
        Ok(Err(error)) => super::print_response(&error),
        Err(err) => {
            print_agent_transport_error(err, "cli:agent:start", "agent_start_transport_failed")
        }
    }
}

fn agent_list(params: bindings::List) -> std::io::Result<i32> {
    let mut response = request_agent_list("cli:agent:list")?;
    retain_agents_with_status(&mut response, &params.statuses);
    super::print_response(&response)
}

fn request_agent_list(id: &str) -> std::io::Result<serde_json::Value> {
    super::send_request(&Request {
        id: id.into(),
        method: Method::AgentList(EmptyParams::default()),
    })
}

fn listed_agents(response: &serde_json::Value) -> &[serde_json::Value] {
    response["result"]["agents"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default()
}

fn status_matches(agent: &serde_json::Value, statuses: &[AgentStatus]) -> bool {
    statuses
        .iter()
        .any(|status| serde_json::to_value(status).ok().as_ref() == Some(&agent["agent_status"]))
}

/// Keeps only agents in one of `statuses`; an empty filter keeps all of them.
fn retain_agents_with_status(response: &mut serde_json::Value, statuses: &[AgentStatus]) {
    if statuses.is_empty() {
        return;
    }
    if let Some(agents) = response["result"]["agents"].as_array_mut() {
        agents.retain(|agent| status_matches(agent, statuses));
    }
}

/// Summary order puts states that need the user first.
const SUMMARY_ORDER: [AgentStatus; 5] = [
    AgentStatus::Blocked,
    AgentStatus::Working,
    AgentStatus::Done,
    AgentStatus::Idle,
    AgentStatus::Unknown,
];

fn summary_counts(agents: &[serde_json::Value]) -> Vec<(AgentStatus, usize)> {
    SUMMARY_ORDER
        .iter()
        .map(|status| {
            let count = agents
                .iter()
                .filter(|agent| status_matches(agent, std::slice::from_ref(status)))
                .count();
            (*status, count)
        })
        .collect()
}

fn status_name(status: AgentStatus) -> String {
    serde_json::to_value(status)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn summary_line(agents: &[serde_json::Value]) -> String {
    let parts: Vec<String> = summary_counts(agents)
        .into_iter()
        .filter(|(_, count)| *count > 0)
        .map(|(status, count)| format!("{count} {}", status_name(status)))
        .collect();
    if parts.is_empty() {
        "no agents".to_owned()
    } else {
        parts.join(" · ")
    }
}

fn summary_json(agents: &[serde_json::Value]) -> serde_json::Value {
    let mut summary = serde_json::Map::new();
    summary.insert("total".into(), agents.len().into());
    for (status, count) in summary_counts(agents) {
        summary.insert(status_name(status), count.into());
    }
    serde_json::Value::Object(summary)
}

fn agent_summary(params: bindings::Summary) -> std::io::Result<i32> {
    let response = request_agent_list("cli:agent:summary")?;
    if response.get("error").is_some() {
        return super::print_response(&response);
    }
    let agents = listed_agents(&response);
    if params.json {
        println!("{}", summary_json(agents));
    } else {
        println!("{}", summary_line(agents));
    }
    Ok(0)
}

const WAIT_ALL_POLL_INTERVAL: Duration = Duration::from_millis(250);
const WAIT_ALL_DEFAULT_STATES: [AgentStatus; 3] =
    [AgentStatus::Idle, AgentStatus::Done, AgentStatus::Blocked];

fn every_agent_settled(agents: &[serde_json::Value], statuses: &[AgentStatus]) -> bool {
    agents.iter().all(|agent| status_matches(agent, statuses))
}

fn agent_wait_all(params: bindings::WaitAll) -> std::io::Result<i32> {
    let statuses = if params.until.is_empty() {
        WAIT_ALL_DEFAULT_STATES.to_vec()
    } else {
        params.until
    };
    let deadline = params
        .timeout
        .map(|ms| Instant::now() + Duration::from_millis(ms));
    loop {
        let response = request_agent_list("cli:agent:wait-all")?;
        if response.get("error").is_some()
            || every_agent_settled(listed_agents(&response), &statuses)
        {
            return super::print_response(&response);
        }
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            return super::print_response(&cli_agent_error(
                "cli:agent:wait-all",
                "timeout",
                "timed out waiting for every agent to settle",
            ));
        }
        std::thread::sleep(WAIT_ALL_POLL_INTERVAL);
    }
}

fn rule_suggestion_json(suggestion: &crate::detect::manifest::RuleSuggestion) -> serde_json::Value {
    serde_json::json!({
        "agent": suggestion.agent,
        "current_state": crate::detect::manifest::agent_state_label(suggestion.current_state),
        "current_rule": suggestion.current_rule.as_ref().map(|rule| &rule.id),
        "phrases": suggestion.phrases,
        "priority": suggestion.priority,
        "verified": suggestion.verified,
        "rule": suggestion.toml,
    })
}

fn rule_suggestion_text(suggestion: &crate::detect::manifest::RuleSuggestion) -> String {
    let current = match &suggestion.current_rule {
        Some(rule) => format!(
            "{} (rule {}, priority {})",
            crate::detect::manifest::agent_state_label(suggestion.current_state),
            rule.id,
            rule.priority
        ),
        None => format!(
            "{} (no rule matched)",
            crate::detect::manifest::agent_state_label(suggestion.current_state)
        ),
    };
    let check = if suggestion.verified {
        "matches this screen"
    } else {
        "does NOT match this screen; edit it before use"
    };
    format!(
        "agent: {}\ndetected today: {current}\nsuggested rule ({check}):\n\n{}\nnext: add it to a copy of the {} manifest, run herdr agent check-manifest, then herdr server reload-agent-manifests",
        suggestion.agent, suggestion.toml, suggestion.agent
    )
}

fn agent_suggest_rule(params: bindings::SuggestRule) -> std::io::Result<i32> {
    let id = params
        .id
        .clone()
        .unwrap_or_else(|| format!("suggested_{}", params.state));
    let result = std::fs::read_to_string(&params.file)
        .map_err(|err| format!("cannot read {}: {err}", params.file))
        .and_then(|screen| {
            crate::detect::manifest::suggest_rule(&params.agent, &screen, params.state, &id)
        });
    match (result, params.json) {
        (Ok(suggestion), true) => println!("{}", rule_suggestion_json(&suggestion)),
        (Ok(suggestion), false) => println!("{}", rule_suggestion_text(&suggestion)),
        (Err(error), true) => {
            eprintln!("{}", serde_json::json!({"ok": false, "error": error}));
            return Ok(1);
        }
        (Err(error), false) => {
            eprintln!("error: {error}");
            return Ok(1);
        }
    }
    Ok(0)
}

fn percent(value: Option<f64>) -> String {
    value.map_or_else(|| "-".to_owned(), |value| format!("{:.1}%", value * 100.0))
}

fn eval_rule_text(rule: Option<&crate::detect::manifest::MatchedRule>) -> String {
    rule.map_or_else(
        || "no rule matched".to_owned(),
        |rule| format!("rule {}, priority {}", rule.id, rule.priority),
    )
}

/// The text report of `agent eval`: accuracy, a confusion matrix, per-state precision and recall,
/// and the misclassified screens.
fn eval_report_text(agent: &str, cases: &[crate::detect::manifest::EvalCase]) -> String {
    use crate::detect::manifest::{agent_state_label, score_states};
    let correct = cases
        .iter()
        .filter(|case| case.expected == case.detected)
        .count();
    let scores = score_states(cases);
    let mut out = format!(
        "agent: {agent} · {} screens · accuracy {} ({correct}/{})\n\n",
        cases.len(),
        percent(Some(correct as f64 / cases.len() as f64)),
        cases.len()
    );
    out.push_str(&format!("{:<20}", "expected \\ detected"));
    for score in &scores {
        out.push_str(&format!("{:>9}", agent_state_label(score.state)));
    }
    out.push('\n');
    for row in scores.iter().filter(|score| score.expected > 0) {
        out.push_str(&format!("{:<20}", agent_state_label(row.state)));
        for column in &scores {
            let count = cases
                .iter()
                .filter(|case| case.expected == row.state && case.detected == column.state)
                .count();
            out.push_str(&format!("{count:>9}"));
        }
        out.push('\n');
    }
    out.push_str(&format!(
        "\n{:<10}{:>11}{:>9}{:>9}\n",
        "state", "precision", "recall", "screens"
    ));
    for score in &scores {
        out.push_str(&format!(
            "{:<10}{:>11}{:>9}{:>9}\n",
            agent_state_label(score.state),
            percent(score.precision()),
            percent(score.recall()),
            score.expected
        ));
    }
    let wrong: Vec<_> = cases
        .iter()
        .filter(|case| case.expected != case.detected)
        .collect();
    if wrong.is_empty() {
        out.push_str("\nevery screen matches its folder");
    } else {
        out.push_str("\nmisclassified:");
        for case in wrong {
            out.push_str(&format!(
                "\n  {}: expected {}, detected {} ({})",
                case.screen,
                agent_state_label(case.expected),
                agent_state_label(case.detected),
                eval_rule_text(case.rule.as_ref())
            ));
        }
    }
    out
}

fn eval_report_json(agent: &str, cases: &[crate::detect::manifest::EvalCase]) -> serde_json::Value {
    use crate::detect::manifest::{agent_state_label, score_states};
    let correct = cases
        .iter()
        .filter(|case| case.expected == case.detected)
        .count();
    let scores = score_states(cases);
    let matrix: serde_json::Map<String, serde_json::Value> = scores
        .iter()
        .filter(|score| score.expected > 0)
        .map(|row| {
            let counts: serde_json::Map<String, serde_json::Value> = scores
                .iter()
                .map(|column| {
                    let count = cases
                        .iter()
                        .filter(|case| case.expected == row.state && case.detected == column.state)
                        .count();
                    (agent_state_label(column.state).to_owned(), count.into())
                })
                .collect();
            (agent_state_label(row.state).to_owned(), counts.into())
        })
        .collect();
    serde_json::json!({
        "ok": correct == cases.len(),
        "agent": agent,
        "screens": cases.len(),
        "correct": correct,
        "accuracy": correct as f64 / cases.len() as f64,
        "matrix": matrix,
        "states": scores.iter().map(|score| serde_json::json!({
            "state": agent_state_label(score.state),
            "precision": score.precision(),
            "recall": score.recall(),
            "expected": score.expected,
            "detected": score.detected,
        })).collect::<Vec<_>>(),
        "misclassified": cases.iter().filter(|case| case.expected != case.detected).map(|case| serde_json::json!({
            "screen": case.screen,
            "expected": agent_state_label(case.expected),
            "detected": agent_state_label(case.detected),
            "rule": case.rule.as_ref().map(|rule| rule.id.clone()),
        })).collect::<Vec<_>>(),
    })
}

fn agent_eval(params: bindings::Eval) -> std::io::Result<i32> {
    let result = crate::detect::manifest::load_eval_corpus(std::path::Path::new(&params.dir))
        .and_then(|screens| crate::detect::manifest::evaluate_screens(&params.agent, &screens));
    let cases = match result {
        Ok(cases) => cases,
        Err(error) if params.json => {
            eprintln!("{}", serde_json::json!({"ok": false, "error": error}));
            return Ok(1);
        }
        Err(error) => {
            eprintln!("error: {error}");
            return Ok(1);
        }
    };
    if params.json {
        println!("{}", eval_report_json(&params.agent, &cases));
    } else {
        println!("{}", eval_report_text(&params.agent, &cases));
    }
    Ok(i32::from(
        cases.iter().any(|case| case.expected != case.detected),
    ))
}

/// Longest text a dashboard column shows before it is cut with "…".
fn fit(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_owned();
    }
    let mut cut: String = text.chars().take(width.saturating_sub(1)).collect();
    cut.push('…');
    cut
}

fn agent_kind(agent: &serde_json::Value) -> &str {
    agent["display_agent"]
        .as_str()
        .or_else(|| agent["agent"].as_str())
        .unwrap_or("-")
}

fn agent_display_name(agent: &serde_json::Value) -> &str {
    agent["name"]
        .as_str()
        .or_else(|| agent["title"].as_str())
        .or_else(|| agent["terminal_id"].as_str())
        .unwrap_or("-")
}

/// Position of a status in the dashboard: states that need the user come first.
fn status_rank(agent: &serde_json::Value) -> usize {
    SUMMARY_ORDER
        .iter()
        .position(|status| status_matches(agent, std::slice::from_ref(status)))
        .unwrap_or(SUMMARY_ORDER.len())
}

/// One dashboard frame: the summary line, then one row per agent, most urgent first.
fn top_frame(agents: &[serde_json::Value]) -> String {
    let mut rows: Vec<&serde_json::Value> = agents.iter().collect();
    rows.sort_by(|a, b| {
        status_rank(a)
            .cmp(&status_rank(b))
            .then_with(|| a["pane_id"].as_str().cmp(&b["pane_id"].as_str()))
    });
    let mut frame = format!("herdr agents · {}", summary_line(agents));
    if rows.is_empty() {
        return frame;
    }
    frame.push_str(&format!(
        "\n\n{:<8}  {:<12}  {:<24}  PANE",
        "STATE", "AGENT", "NAME"
    ));
    for agent in rows {
        let focused = if agent["focused"].as_bool() == Some(true) {
            " *"
        } else {
            ""
        };
        frame.push_str(&format!(
            "\n{:<8}  {:<12}  {:<24}  {}{focused}",
            agent["agent_status"].as_str().unwrap_or("unknown"),
            fit(agent_kind(agent), 12),
            fit(agent_display_name(agent), 24),
            agent["pane_id"].as_str().unwrap_or("-"),
        ));
    }
    frame
}

fn agent_top(params: bindings::Top) -> std::io::Result<i32> {
    use std::io::Write as _;
    loop {
        let response = request_agent_list("cli:agent:top")?;
        if response.get("error").is_some() {
            return super::print_response(&response);
        }
        let frame = top_frame(listed_agents(&response));
        if params.once {
            println!("{frame}");
            return Ok(0);
        }
        let mut stdout = std::io::stdout().lock();
        // Clear the screen and move home, so each frame replaces the previous one.
        write!(
            stdout,
            "\x1b[2J\x1b[H{frame}\n\nrefreshing every {}ms · ctrl-c to quit\n",
            params.interval
        )?;
        stdout.flush()?;
        drop(stdout);
        std::thread::sleep(Duration::from_millis(params.interval));
    }
}

/// An agent that returns to idle or done this soon after the prompt may never show working.
const RACE_IDLE_GRACE: Duration = Duration::from_secs(5);
const RACE_POLL_INTERVAL: Duration = Duration::from_millis(250);

/// One contestant of `herdr agent race`.
struct Racer {
    target: String,
    terminal_id: String,
    agent: String,
    seen_working: bool,
    /// Time from the race start until this racer's prompt was accepted; its clock starts there, so
    /// racers prompted later are not charged for the earlier sends.
    head_start: Duration,
    finish: Option<(Duration, &'static str)>,
}

/// Updates every unfinished racer from one `agent list` snapshot taken `elapsed` after the start.
fn observe_race(racers: &mut [Racer], agents: &[serde_json::Value], elapsed: Duration) {
    for racer in racers.iter_mut().filter(|racer| racer.finish.is_none()) {
        let elapsed = elapsed.saturating_sub(racer.head_start);
        let Some(agent) = agents
            .iter()
            .find(|agent| agent["terminal_id"].as_str() == Some(racer.terminal_id.as_str()))
        else {
            racer.finish = Some((elapsed, "gone"));
            continue;
        };
        match agent["agent_status"].as_str().unwrap_or("unknown") {
            "working" => racer.seen_working = true,
            "blocked" => racer.finish = Some((elapsed, "blocked")),
            // A racer may start out idle or done, so that only counts once it has worked.
            "idle" | "done" if racer.seen_working || elapsed >= RACE_IDLE_GRACE => {
                racer.finish = Some((elapsed, "done"));
            }
            _ => {}
        }
    }
}

/// Finished racers ranked by time, then blocked, gone, and timed-out ones without a rank.
fn race_results(racers: &[Racer]) -> Vec<serde_json::Value> {
    let mut order: Vec<&Racer> = racers.iter().collect();
    order.sort_by_key(|racer| match racer.finish {
        Some((time, "done")) => (0, time),
        Some((time, _)) => (1, time),
        None => (2, Duration::ZERO),
    });
    let mut rank = 0;
    order
        .into_iter()
        .map(|racer| {
            let (outcome, seconds) = match racer.finish {
                Some((time, outcome)) => (outcome, Some(time.as_secs_f64())),
                None => ("timeout", None),
            };
            let place = (outcome == "done").then(|| {
                rank += 1;
                rank
            });
            serde_json::json!({
                "rank": place,
                "target": racer.target,
                "agent": racer.agent,
                "terminal_id": racer.terminal_id,
                "outcome": outcome,
                "seconds": seconds.map(|value| (value * 10.0).round() / 10.0),
            })
        })
        .collect()
}

fn race_table(prompt: &str, results: &[serde_json::Value]) -> String {
    let mut table = format!("race: {}\n", fit(prompt, 60));
    for result in results {
        let place = result["rank"]
            .as_u64()
            .map_or_else(|| "-".to_owned(), |rank| format!("{rank}."));
        let time = result["seconds"]
            .as_f64()
            .map_or_else(|| "-".to_owned(), |seconds| format!("{seconds:.1}s"));
        let note = match (result["rank"].as_u64(), result["outcome"].as_str()) {
            (Some(1), _) => "  winner",
            (_, Some("blocked")) => "  needs you",
            _ => "",
        };
        table.push_str(&format!(
            "\n{place:<3} {:<20} {:<12} {:<8} {time:>7}{note}",
            fit(result["target"].as_str().unwrap_or("-"), 20),
            fit(result["agent"].as_str().unwrap_or("-"), 12),
            result["outcome"].as_str().unwrap_or("-"),
        ));
    }
    table
}

fn race_error(message: String) -> std::io::Result<i32> {
    eprintln!(
        "{}",
        cli_agent_error("cli:agent:race", "race_not_started", message)
    );
    Ok(1)
}

fn agent_race(params: bindings::Race) -> std::io::Result<i32> {
    let mut racers: Vec<Racer> = Vec::new();
    for target in &params.targets {
        let response = resolve_agent_target(target, "cli:agent:race:resolve")?;
        if response.get("error").is_some() {
            eprintln!("{response}");
            return Ok(1);
        }
        let agent = &response["result"]["agent"];
        let terminal_id = agent["terminal_id"].as_str().unwrap_or_default().to_owned();
        if racers.iter().any(|racer| racer.terminal_id == terminal_id) {
            return race_error(format!("{target} is already in this race"));
        }
        let status = agent["agent_status"].as_str().unwrap_or("unknown");
        if !matches!(status, "idle" | "done") {
            return race_error(format!(
                "{target} is {status}; every agent must be idle or done before the race"
            ));
        }
        racers.push(Racer {
            target: target.clone(),
            terminal_id,
            agent: agent_kind(agent).to_owned(),
            seen_working: false,
            head_start: Duration::ZERO,
            finish: None,
        });
    }
    let start = Instant::now();
    for racer in &mut racers {
        let response = super::send_request(&Request {
            id: "cli:agent:race:prompt".into(),
            method: Method::AgentPrompt(AgentPromptParams {
                target: racer.target.clone(),
                text: params.prompt.clone(),
                wait: None,
            }),
        })?;
        if response.get("error").is_some() {
            eprintln!("{response}");
            return Ok(1);
        }
        racer.head_start = start.elapsed();
    }
    let deadline = params.timeout.map(Duration::from_millis);
    while racers.iter().any(|racer| racer.finish.is_none()) {
        std::thread::sleep(RACE_POLL_INTERVAL);
        let response = request_agent_list("cli:agent:race")?;
        if response.get("error").is_some() {
            return super::print_response(&response);
        }
        observe_race(&mut racers, listed_agents(&response), start.elapsed());
        if deadline.is_some_and(|deadline| start.elapsed() >= deadline) {
            break;
        }
    }
    let results = race_results(&racers);
    if params.json {
        println!(
            "{}",
            serde_json::json!({"prompt": params.prompt, "results": results})
        );
    } else {
        println!("{}", race_table(&params.prompt, &results));
    }
    Ok(0)
}

fn manifest_check_json(check: &crate::detect::manifest::ManifestCheck) -> serde_json::Value {
    serde_json::json!({
        "ok": true,
        "id": check.id,
        "agent": check.agent,
        "version": check.version,
        "rules": check.rules,
        "install_path": check.install_path.as_ref().map(|path| path.display().to_string()),
        "warnings": check.warnings,
    })
}

fn manifest_check_text(check: &crate::detect::manifest::ManifestCheck) -> String {
    let mut text = format!(
        "ok: {} manifest, {} rules, version {}",
        check.agent.unwrap_or(check.id.as_str()),
        check.rules,
        check.version.as_deref().unwrap_or("none")
    );
    if let Some(path) = &check.install_path {
        text.push_str(&format!("\ninstall as: {}", path.display()));
    }
    for warning in &check.warnings {
        text.push_str(&format!("\nwarning: {warning}"));
    }
    text
}

fn agent_check_manifest(params: bindings::CheckManifest) -> std::io::Result<i32> {
    let result = std::fs::read_to_string(&params.path)
        .map_err(|err| format!("cannot read {}: {err}", params.path))
        .and_then(|content| crate::detect::manifest::check_manifest(&content));
    match (result, params.json) {
        (Ok(check), true) => println!("{}", manifest_check_json(&check)),
        (Ok(check), false) => println!("{}", manifest_check_text(&check)),
        (Err(error), true) => {
            eprintln!("{}", serde_json::json!({"ok": false, "error": error}));
            return Ok(1);
        }
        (Err(error), false) => {
            eprintln!("error: {error}");
            return Ok(1);
        }
    }
    Ok(0)
}

fn agent_get(params: AgentTarget) -> std::io::Result<i32> {
    super::print_response(&super::send_request(&Request {
        id: "cli:agent:get".into(),
        method: Method::AgentGet(params),
    })?)
}

fn agent_focus(params: AgentTarget) -> std::io::Result<i32> {
    super::print_response(&super::send_request(&Request {
        id: "cli:agent:focus".into(),
        method: Method::AgentFocus(params),
    })?)
}

fn agent_attach(params: bindings::Attach) -> std::io::Result<i32> {
    let bindings::Attach { target, takeover } = params;

    let response = resolve_agent_target(&target, "cli:agent:attach:resolve")?;
    if response.get("error").is_some() {
        eprintln!("{}", serde_json::to_string(&response).unwrap());
        return Ok(1);
    }
    let Some(terminal_id) = response["result"]["agent"]["terminal_id"].as_str() else {
        eprintln!("agent attach failed: response did not include terminal_id");
        return Ok(1);
    };
    crate::client::run_terminal_attach(terminal_id.to_owned(), takeover)?;
    Ok(0)
}

fn agent_wait(params: AgentWaitParams) -> std::io::Result<i32> {
    super::print_response(&super::send_request(&Request {
        id: "cli:agent:wait".into(),
        method: Method::AgentWait(params),
    })?)
}

fn wait_for_named_agent(
    name: &str,
    fallback_pane_id: &str,
    timeout: Duration,
    expected_kind: &str,
    expected_terminal_id: &str,
) -> std::io::Result<Result<serde_json::Value, serde_json::Value>> {
    let deadline = Instant::now().checked_add(timeout);
    let mut first_poll = true;
    loop {
        if deadline.is_some_and(|deadline| Instant::now() >= deadline) {
            // Let the server reconcile its matching startup deadline before
            // returning so the pending name is immediately reusable.
            let _ = resolve_agent_target_unchecked(name, "cli:agent:start:timeout");
            return Ok(Err(agent_wait_timeout()));
        }
        let poll_id = "cli:agent:start";
        let mut response = if first_poll {
            first_poll = false;
            resolve_agent_target(name, poll_id)?
        } else {
            resolve_agent_target_unchecked(name, poll_id)?
        };
        if response.get("error").is_some() {
            response = resolve_agent_target_unchecked(fallback_pane_id, poll_id)?;
            if response.get("error").is_some() {
                std::thread::sleep(AGENT_START_POLL_INTERVAL);
                continue;
            }
        }
        let agent = &response["result"]["agent"];
        let outcome = if agent["terminal_id"].as_str() != Some(expected_terminal_id) {
            Some(Err(agent_name_lost_error("cli:agent:start", name)))
        } else if let Some(actual) = agent["agent"]
            .as_str()
            .filter(|actual| *actual != expected_kind)
        {
            Some(Err(cli_agent_error(
                "cli:agent:start",
                "agent_kind_mismatch",
                format!("expected {expected_kind}, detected {actual}"),
            )))
        } else if agent["name"].as_str() != Some(name) {
            Some(Err(agent_name_lost_error("cli:agent:start", name)))
        } else {
            match agent["agent_status"].as_str() {
                Some("blocked") => Some(Err(cli_agent_error(
                    "cli:agent:start",
                    "agent_not_ready",
                    format!("agent {name} is blocked during startup and is not ready for prompts"),
                ))),
                Some("unknown")
                    if expected_kind == "codex"
                        && agent["interactive_ready"].as_bool() == Some(true) =>
                {
                    Some(Ok(agent.clone()))
                }
                Some("working" | "unknown") => None,
                Some("idle" | "done") if agent["interactive_ready"].as_bool() == Some(true) => {
                    Some(Ok(agent.clone()))
                }
                Some("idle" | "done") if !agent["launch_pending"].as_bool().unwrap_or(false) => {
                    Some(Err(cli_agent_error(
                        "cli:agent:start",
                        "agent_start_failed",
                        "agent process exited before becoming interactive",
                    )))
                }
                _ => None,
            }
        };
        if let Some(outcome) = outcome {
            return Ok(outcome);
        }
        std::thread::sleep(AGENT_START_POLL_INTERVAL);
    }
}

fn pane_terminal_id(pane_id: &str) -> std::io::Result<Option<String>> {
    let response = super::send_request(&Request {
        id: "cli:agent:start:pane".into(),
        method: Method::PaneGet(PaneTarget {
            pane_id: pane_id.to_owned(),
        }),
    })?;
    Ok(response["result"]["pane"]["terminal_id"]
        .as_str()
        .map(str::to_owned))
}

fn pane_shell_is_initializing(pane_id: &str) -> std::io::Result<bool> {
    let response = super::send_request(&Request {
        id: "cli:agent:start:process_info".into(),
        method: Method::PaneProcessInfo(PaneProcessInfoParams {
            pane_id: Some(pane_id.to_owned()),
        }),
    })?;
    Ok(process_info_shows_shell_initialization(
        &response["result"]["process_info"],
    ))
}

#[cfg(unix)]
fn process_info_shows_shell_initialization(process_info: &serde_json::Value) -> bool {
    let Some(shell_pid) = process_info["shell_pid"].as_u64() else {
        return false;
    };
    if process_info["foreground_process_group_id"].as_u64() != Some(shell_pid) {
        return false;
    }
    process_info["foreground_processes"]
        .as_array()
        .is_some_and(|processes| {
            processes.iter().any(|process| {
                process["pid"].as_u64() == Some(shell_pid)
                    && (process["name"]
                        .as_str()
                        .is_some_and(crate::platform::is_pane_shell_process_name)
                        || process["argv"]
                            .as_array()
                            .and_then(|argv| argv.first())
                            .and_then(serde_json::Value::as_str)
                            .is_some_and(crate::platform::is_pane_shell_process_name))
            })
        })
}

// Windows exposes no foreground process group, so shell initialization is not
// observable and a busy `agent.start` is not retried there.
#[cfg(not(unix))]
fn process_info_shows_shell_initialization(_process_info: &serde_json::Value) -> bool {
    false
}

fn agent_name_lost_error(request_id: &str, expected_name: &str) -> serde_json::Value {
    cli_agent_error(
        request_id,
        "agent_name_not_found",
        format!("named agent {expected_name} no longer owns the target terminal"),
    )
}

fn print_agent_transport_error(
    err: std::io::Error,
    request_id: &str,
    code: &str,
) -> std::io::Result<i32> {
    if super::protocol_mismatch_was_reported(&err) {
        return Ok(1);
    }
    // A dead-server marker reaches here from `send_request` in the agent
    // startup path; surface its deferred response exactly once instead of
    // printing a second, generic transport-error line.
    if let Some(response) = super::server_not_running_reported_response(&err) {
        let value = serde_json::to_value(response).map_err(std::io::Error::other)?;
        return super::print_response(&value);
    }
    super::print_response(&cli_agent_error(request_id, code, err.to_string()))
}

fn agent_wait_timeout() -> serde_json::Value {
    cli_agent_error(
        "cli:agent:start",
        "timeout",
        "timed out waiting for agent startup",
    )
}

fn cli_agent_error(id: &str, code: &str, message: impl Into<String>) -> serde_json::Value {
    serde_json::json!({
        "id": id,
        "error": { "code": code, "message": message.into() }
    })
}

fn resolve_agent_target(target: &str, request_id: &str) -> std::io::Result<serde_json::Value> {
    super::send_request(&agent_get_request(target, request_id))
}

fn resolve_agent_target_unchecked(
    target: &str,
    request_id: &str,
) -> std::io::Result<serde_json::Value> {
    super::send_request_unchecked(&agent_get_request(target, request_id))
}

fn agent_get_request(target: &str, request_id: &str) -> Request {
    Request {
        id: request_id.into(),
        method: Method::AgentGet(AgentTarget {
            target: target.to_owned(),
        }),
    }
}

fn agent_rename(params: AgentRenameParams) -> std::io::Result<i32> {
    super::print_response(&super::send_request(&Request {
        id: "cli:agent:rename".into(),
        method: Method::AgentRename(params),
    })?)
}

fn agent_prompt(params: AgentPromptParams) -> std::io::Result<i32> {
    let response = super::send_request(&Request {
        id: "cli:agent:prompt".into(),
        method: Method::AgentPrompt(params),
    })?;
    super::print_response(&response)
}

fn agent_send_keys(params: AgentSendKeysParams) -> std::io::Result<i32> {
    super::print_response(&super::send_request(&Request {
        id: "cli:agent:send-keys".into(),
        method: Method::AgentSendKeys(params),
    })?)
}

fn agent_read(params: AgentReadParams) -> std::io::Result<i32> {
    let response = super::send_request(&Request {
        id: "cli:agent:read".into(),
        method: Method::AgentRead(params),
    })?;
    super::print_read_response(&response)
}
