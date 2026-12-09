use clap::{ArgGroup, ArgMatches, Command};

use crate::api::schema::agents::{
    AgentPromptProjection, AgentPromptWaitProjection, AgentReadProjection, AgentRenameProjection,
    AgentSendKeysProjection, AgentStartProjection, AgentWaitProjection,
};
use crate::api::schema::{
    AgentPromptParams, AgentReadParams, AgentRenameParams, AgentSendKeysParams, AgentStartParams,
    AgentStatus, AgentTarget, AgentWaitParams, ReadFormat, ReadSource, READ_FORMATS, READ_SOURCES,
};
pub(crate) use crate::cli::projection::optional_text;
use crate::cli::projection::{
    choices, cli_projection, parse_choice, Choice, Field, Input, ParseError,
};

const STATUSES: &[Choice<AgentStatus>] = &[
    Choice::new("idle", AgentStatus::Idle),
    Choice::new("working", AgentStatus::Working),
    Choice::new("blocked", AgentStatus::Blocked),
    Choice::new("done", AgentStatus::Done),
    Choice::new("unknown", AgentStatus::Unknown),
];
const SUGGEST_STATES: &[Choice<&'static str>] = &[
    Choice::new("blocked", "blocked"),
    Choice::new("idle", "idle"),
    Choice::new("working", "working"),
];
const EXPLAIN_FORMATS: &[Choice<bool>] = &[Choice::new("text", false), Choice::new("json", true)];

pub(crate) fn target() -> Input<String> {
    text_position("target", "TARGET", 0)
}

pub(crate) fn text_position(
    name: &'static str,
    value_name: &'static str,
    index: usize,
) -> Input<String> {
    Input::positional(name, index, |slot, value| {
        *slot = value.to_owned();
        Ok(())
    })
    .value_name(value_name)
}

pub(crate) fn until() -> Input<Vec<AgentStatus>> {
    Input::<Vec<AgentStatus>>::value("until", "STATUS", |slot, value| {
        slot.push(parse_choice(STATUSES, "agent status", value)?);
        Ok(())
    })
    .configure(|arg| choices(arg, STATUSES))
}

/// Repeatable `--status` filter for `agent list`.
pub(crate) fn status_filter() -> Input<Vec<AgentStatus>> {
    Input::<Vec<AgentStatus>>::value("status", "STATUS", |slot, value| {
        slot.push(parse_choice(STATUSES, "agent status", value)?);
        Ok(())
    })
    .configure(|arg| choices(arg, STATUSES))
    .help("Only list agents in this state; repeat to accept several")
}

pub(crate) fn timeout() -> Input<Option<u64>> {
    Input::value("timeout", "MS", |slot, value| {
        *slot = Some(super::super::parse_u64_flag("--timeout", value)?);
        Ok(())
    })
    .configure(|arg| arg.value_parser(clap::builder::ValueParser::new(validate_timeout)))
}

fn validate_timeout(value: &str) -> Result<String, String> {
    super::super::parse_u64_flag("--timeout", value)
        .map(|_| value.to_owned())
        .map_err(|error| error.to_string())
}

pub(crate) fn source() -> Input<ReadSource> {
    Input::value("source", "SOURCE", |slot, value| {
        *slot = parse_choice(READ_SOURCES, "read source", value)?;
        Ok(())
    })
    .configure(|arg| choices(arg, READ_SOURCES))
}

pub(crate) fn format() -> Input<ReadFormat> {
    Input::value("format", "FORMAT", |slot, value| {
        *slot = parse_choice(READ_FORMATS, "read format", value)?;
        Ok(())
    })
    .configure(|arg| choices(arg, READ_FORMATS))
}

pub(crate) fn ansi() -> Input<ReadFormat> {
    Input::flag("ansi", |slot, _| {
        *slot = ReadFormat::Ansi;
        Ok(())
    })
}

pub(crate) fn lines() -> Input<Option<u32>> {
    Input::value("lines", "N", |slot, value| {
        *slot = Some(super::super::parse_u32_flag("--lines", value)?);
        Ok(())
    })
}

pub(crate) fn keys() -> Input<Vec<String>> {
    Input::<Vec<String>>::positional("key", 1, |slot, value| {
        slot.push(value.to_owned());
        Ok(())
    })
    .value_name("KEY")
    .configure(|arg| arg.num_args(1..))
    .verbatim()
}

pub(crate) fn agent_args() -> Input<Vec<String>> {
    Input::<Vec<String>>::positional("agent_args", 1, |slot, value| {
        slot.push(value.to_owned());
        Ok(())
    })
    .value_name("AGENT_ARG")
    .configure(|arg| arg.required(false).num_args(0..).last(true))
}

pub(crate) fn kind() -> Input<String> {
    Input::value("kind", "KIND", |slot, value| {
        *slot = value.to_owned();
        Ok(())
    })
    .required()
    .configure(|arg| arg.value_parser(AgentKindCodec))
    .help("Supported agent kind and canonical executable")
}

/// Lists kinds for help and completion. Only the final `--kind` is validated, by
/// `agent_start`, so an overwritten earlier value is not rejected.
#[derive(Clone)]
struct AgentKindCodec;

impl clap::builder::TypedValueParser for AgentKindCodec {
    type Value = String;

    fn parse_ref(
        &self,
        command: &Command,
        argument: Option<&clap::Arg>,
        value: &std::ffi::OsStr,
    ) -> Result<String, clap::Error> {
        clap::builder::StringValueParser::new().parse_ref(command, argument, value)
    }

    fn possible_values(
        &self,
    ) -> Option<Box<dyn Iterator<Item = clap::builder::PossibleValue> + '_>> {
        Some(Box::new(crate::detect::Agent::ALL.into_iter().map(
            |agent| clap::builder::PossibleValue::new(crate::detect::agent_label(agent)),
        )))
    }
}

pub(crate) fn pane() -> Input<String> {
    Input::value("pane", "ID", |slot, value| {
        *slot = super::super::normalize_pane_id(value);
        Ok(())
    })
    .required()
    .help("Existing pane at an interactive shell prompt")
}

pub(crate) fn rename_name() -> Input<Option<String>> {
    Input::positional("name", 1, |slot, value| {
        *slot = Some(value.to_owned());
        Ok(())
    })
    .value_name("NAME")
    .verbatim()
    .configure(|arg| arg.required(false).conflicts_with("clear"))
}

pub(crate) fn clear_name() -> Input<Option<String>> {
    Input::flag("clear", |slot, _| {
        *slot = None;
        Ok(())
    })
}

pub(crate) fn wait_presence() -> Input<Option<crate::api::schema::AgentPromptWaitOptions>> {
    Input::flag("wait", |slot, _| {
        *slot = Some(crate::api::schema::AgentPromptWaitOptions {
            until: Vec::new(),
            timeout_ms: None,
            submission_deadline: None,
        });
        Ok(())
    })
    .help("Wait for the first matching state observed after submission")
}

cli_projection! {
    pub(crate) TargetProjection for AgentTarget {
        target => Field::new(String::new()).input(target()),
    }
}

pub(crate) struct Attach {
    pub(crate) target: String,
    pub(crate) takeover: bool,
}

cli_projection! {
    AttachProjection for Attach {
        target => Field::new(String::new()).input(target()),
        takeover => Field::new(false).input(Input::flag("takeover", |slot, _| { *slot = true; Ok(()) })),
    }
}

pub(crate) struct Explain {
    pub(crate) target: Option<String>,
    pub(crate) file: Option<String>,
    pub(crate) agent: Option<String>,
    pub(crate) json: bool,
    pub(crate) verbose: bool,
}

cli_projection! {
    ExplainProjection for Explain {
        target => Field::new(None).input(Input::positional("target", 0, |slot, value| {
            *slot = Some(value.to_owned()); Ok(())
        }).value_name("TARGET").configure(|arg| arg.required(false).allow_hyphen_values(false).conflicts_with("file"))),
        file => Field::new(None).input(optional_text("file", "PATH").path().configure(|arg| arg.requires("agent"))),
        agent => Field::new(None).input(optional_text("agent", "LABEL").configure(|arg| arg.requires("file").conflicts_with("target"))),
        json => Field::new(false)
            .input(Input::flag("json", |slot, _| { *slot = true; Ok(()) }))
            .input(Input::value("format", "FORMAT", |slot, value| { *slot = parse_choice(EXPLAIN_FORMATS, "explain format", value)?; Ok(()) })
                .configure(|arg| choices(arg, EXPLAIN_FORMATS))),
        verbose => Field::new(false).input(Input::flag("verbose", |slot, _| { *slot = true; Ok(()) }).configure(|arg| arg.short('v'))),
    }
}

/// `agent list` filters: an empty list keeps every agent.
pub(crate) struct List {
    pub(crate) statuses: Vec<AgentStatus>,
}

cli_projection! {
    ListProjection for List {
        statuses => Field::new(Vec::new()).input(status_filter()),
    }
}

/// `agent summary` output choice.
pub(crate) struct Summary {
    pub(crate) json: bool,
}

cli_projection! {
    SummaryProjection for Summary {
        json => Field::new(false).input(Input::flag("json", |slot, _| { *slot = true; Ok(()) })),
    }
}

/// `agent wait-all` settle states and optional deadline.
pub(crate) struct WaitAll {
    pub(crate) until: Vec<AgentStatus>,
    pub(crate) timeout: Option<u64>,
}

cli_projection! {
    WaitAllProjection for WaitAll {
        until => Field::new(Vec::new()).input(until()),
        timeout => Field::new(None).input(timeout()),
    }
}

/// `agent check-manifest` input file and output choice.
pub(crate) struct CheckManifest {
    pub(crate) path: String,
    pub(crate) json: bool,
}

cli_projection! {
    CheckManifestProjection for CheckManifest {
        path => Field::new(String::new()).input(text_position("path", "PATH", 0).path()),
        json => Field::new(false).input(Input::flag("json", |slot, _| { *slot = true; Ok(()) })),
    }
}

/// `agent suggest-rule` input screen, agent, wanted state and rule id.
pub(crate) struct SuggestRule {
    pub(crate) file: String,
    pub(crate) agent: String,
    pub(crate) state: &'static str,
    pub(crate) id: Option<String>,
    pub(crate) json: bool,
}

cli_projection! {
    SuggestRuleProjection for SuggestRule {
        file => Field::new(String::new()).input(Input::value("file", "PATH", |slot, value| { *slot = value.to_owned(); Ok(()) }).required().path()
            .help("Saved screen, for example from herdr agent read <TARGET> --source detection")),
        agent => Field::new(String::new()).input(Input::value("agent", "LABEL", |slot, value| { *slot = value.to_owned(); Ok(()) }).required()
            .help("Agent the screen belongs to, such as claude or cursor")),
        state => Field::new("blocked").input(Input::value("state", "STATE", |slot, value| { *slot = parse_choice(SUGGEST_STATES, "rule state", value)?; Ok(()) })
            .configure(|arg| choices(arg, SUGGEST_STATES))
            .help("State the screen should be detected as (default blocked)")),
        id => Field::new(None).input(optional_text("id", "RULE_ID")),
        json => Field::new(false).input(Input::flag("json", |slot, _| { *slot = true; Ok(()) })),
    }
}

/// `agent eval` corpus folder, agent and output choice.
pub(crate) struct Eval {
    pub(crate) dir: String,
    pub(crate) agent: String,
    pub(crate) json: bool,
}

cli_projection! {
    EvalProjection for Eval {
        dir => Field::new(String::new()).input(text_position("dir", "DIR", 0).path()),
        agent => Field::new(String::new()).input(Input::value("agent", "LABEL", |slot, value| { *slot = value.to_owned(); Ok(()) }).required()
            .help("Agent whose installed detection rules are measured, such as claude or devin")),
        json => Field::new(false).input(Input::flag("json", |slot, _| { *slot = true; Ok(()) })),
    }
}

/// `agent top` refresh choice.
pub(crate) struct Top {
    pub(crate) once: bool,
    pub(crate) interval: u64,
}

cli_projection! {
    TopProjection for Top {
        once => Field::new(false).input(Input::flag("once", |slot, _| { *slot = true; Ok(()) })
            .help("Print one frame and exit instead of refreshing")),
        interval => Field::new(1000).input(Input::value("interval", "MS", |slot, value| {
            *slot = value.parse::<u64>().ok().filter(|ms| *ms >= 100).ok_or_else(|| {
                format!("invalid --interval value: {value} (expected milliseconds, at least 100)")
            })?;
            Ok(())
        }).help("Refresh interval in milliseconds (default 1000)")),
    }
}

/// `agent race` contestants, shared prompt and deadline.
pub(crate) struct Race {
    pub(crate) targets: Vec<String>,
    pub(crate) prompt: String,
    pub(crate) timeout: Option<u64>,
    pub(crate) json: bool,
}

cli_projection! {
    RaceProjection for Race {
        targets => Field::new(Vec::new()).input(Input::<Vec<String>>::positional("target", 0, |slot, value| {
            slot.push(value.to_owned());
            Ok(())
        }).configure(|arg| arg.value_name("TARGET").allow_hyphen_values(false).num_args(2..))),
        prompt => Field::new(String::new()).input(Input::value("prompt", "TEXT", |slot, value| { *slot = value.to_owned(); Ok(()) }).required()
            .help("Prompt sent to every agent")),
        timeout => Field::new(None).input(timeout()),
        json => Field::new(false).input(Input::flag("json", |slot, _| { *slot = true; Ok(()) })),
    }
}

pub(crate) enum Operation {
    Top(Top),
    Race(Race),
    SuggestRule(SuggestRule),
    Eval(Eval),
    List(List),
    Summary(Summary),
    WaitAll(WaitAll),
    CheckManifest(CheckManifest),
    Get(AgentTarget),
    Focus(AgentTarget),
    Read(AgentReadParams),
    SendKeys(AgentSendKeysParams),
    Rename(AgentRenameParams),
    Wait(AgentWaitParams),
    Prompt(AgentPromptParams),
    Start(AgentStartParams),
    Attach(Attach),
    Explain(Explain),
}

fn leaf(name: &'static str, arguments: Vec<clap::Arg>, about: &'static str) -> Command {
    crate::cli::projection::command(name, arguments).about(about)
}

pub(crate) fn command() -> Command {
    Command::new("agent")
        .about("Control and inspect agent panes")
        .subcommand_required(true)
        .subcommand(leaf("list", ListProjection::arguments(), "List agents"))
        .subcommand(leaf("summary", SummaryProjection::arguments(), "Count agents by state on one line"))
        .subcommand(leaf("wait-all", WaitAllProjection::arguments(), "Wait until every agent reaches one of the requested states")
            .after_help("Without --until, matches idle, done, or blocked. Polls agent list until every agent matches. Without --timeout, waits indefinitely."))
        .subcommand(leaf("top", TopProjection::arguments(), "Show a live dashboard of every agent")
            .after_help("Lists agents that need you first, then working, done, and idle ones, with a one-line summary. Refreshes until interrupted; --once prints a single frame."))
        .subcommand(leaf("race", RaceProjection::arguments(), "Send one prompt to several agents and rank them by finish time")
            .override_usage("herdr agent race <TARGET> <TARGET>... --prompt TEXT [--timeout MS] [--json]")
            .after_help("Every agent must be idle or done before the race starts. An agent finishes when it returns to idle or done after working; one that stops at a blocking prompt is listed as blocked. Without --timeout, waits until every agent has finished."))
        .subcommand(leaf("suggest-rule", SuggestRuleProjection::arguments(), "Draft a detection rule from a saved screen")
            .override_usage("herdr agent suggest-rule --file PATH --agent LABEL [--state STATE] [--id RULE_ID] [--json]")
            .after_help("Picks the most distinctive lines at the bottom of the screen, sets a priority above the rule that matches the screen today, and checks the draft against the screen. Review the draft, add it to a local override, then run herdr agent check-manifest."))
        .subcommand(leaf("eval", EvalProjection::arguments(), "Measure detection accuracy on a folder of labeled screens")
            .override_usage("herdr agent eval DIR --agent LABEL [--json]")
            .after_help("DIR holds one folder per expected state (idle, working, blocked, unknown) with saved screens as .txt files. Prints accuracy, a confusion matrix, precision and recall per state, and each misclassified screen with the rule that matched it. Exits 1 when any screen is misclassified, so it can guard manifest changes in CI."))
        .subcommand(leaf("check-manifest", CheckManifestProjection::arguments(), "Validate a custom agent detection manifest without installing it")
            .after_help("Runs the same checks Herdr applies to local overrides and prints where the file would be installed. Exits 1 when the manifest is invalid."))
        .subcommand(leaf("get", TargetProjection::arguments(), "Show an agent"))
        .subcommand(leaf("focus", TargetProjection::arguments(), "Focus an agent"))
        .subcommand(leaf("read", AgentReadProjection::arguments(), "Read agent terminal output")
            .override_usage("herdr agent read <TARGET> [OPTIONS]"))
        .subcommand(leaf("send-keys", AgentSendKeysProjection::arguments(), "Send key presses to an agent")
            .after_help("Use esc as the canonical Escape key name; escape is also accepted."))
        .subcommand(leaf("rename", AgentRenameProjection::arguments(), "Rename an agent")
            .override_usage("herdr agent rename <TARGET> <NAME>|--clear")
            .group(ArgGroup::new("rename").args(["name", "clear"]).required(true)))
        .subcommand(leaf("wait", AgentWaitProjection::arguments(), "Wait until an agent reaches one of the requested states")
            .override_usage("herdr agent wait <TARGET> [OPTIONS]")
            .after_help("Without --until, matches idle, done, or blocked. Use --until unknown explicitly when needed. Without --timeout, waits indefinitely."))
        .subcommand(leaf("prompt", AgentPromptProjection::arguments(), "Submit a prompt to an agent")
            .args(AgentPromptWaitProjection::arguments().into_iter().map(|arg| arg.requires("wait")))
            .override_usage("herdr agent prompt <TARGET> <TEXT> [OPTIONS]")
            .after_help("If the agent is already blocked, submission is rejected with agent_blocked before any input is sent. When an accepted submission starts from another non-working state, --wait requires an observed working or blocked state within 5000ms; otherwise it returns agent_prompt_stalled. A caller timeout that expires first returns timeout. It then matches idle, done, or blocked by default, or any exact --until state. It does not track turns: if the agent is already working, that active turn's completion may match."))
        .subcommand(leaf("start", AgentStartProjection::arguments(), "Start a supported interactive agent in an existing pane")
            .override_usage("herdr agent start <NAME> --kind <KIND> --pane <ID> [OPTIONS] [-- [AGENT_ARG]...]")
            .after_help("The pane must be at its interactive shell prompt. Success means the expected agent was detected in the same terminal and is ready for input.\n\nnext: herdr agent prompt <TARGET> <TEXT> --wait"))
        .subcommand(leaf("attach", AttachProjection::arguments(), "Attach directly to an agent terminal")
            .override_usage("herdr agent attach <TARGET> [OPTIONS]"))
        .subcommand(leaf("explain", ExplainProjection::arguments(), "Explain agent detection state")
            .group(ArgGroup::new("explain_source").args(["target", "file"]).required(true)))
}

pub(crate) fn from_matches(matches: &ArgMatches) -> Result<Operation, ParseError> {
    let Some((name, matches)) = matches.subcommand() else {
        return Err(ParseError::Usage("missing agent command".into()));
    };
    Ok(match name {
        "list" => Operation::List(ListProjection::from_matches(matches)?),
        "summary" => Operation::Summary(SummaryProjection::from_matches(matches)?),
        "wait-all" => Operation::WaitAll(WaitAllProjection::from_matches(matches)?),
        "top" => Operation::Top(TopProjection::from_matches(matches)?),
        "race" => Operation::Race(RaceProjection::from_matches(matches)?),
        "suggest-rule" => Operation::SuggestRule(SuggestRuleProjection::from_matches(matches)?),
        "eval" => Operation::Eval(EvalProjection::from_matches(matches)?),
        "check-manifest" => {
            Operation::CheckManifest(CheckManifestProjection::from_matches(matches)?)
        }
        "get" => Operation::Get(TargetProjection::from_matches(matches)?),
        "focus" => Operation::Focus(TargetProjection::from_matches(matches)?),
        "read" => {
            let mut params = AgentReadProjection::from_matches(matches)?;
            params.strip_ansi = !matches!(params.format, ReadFormat::Ansi);
            Operation::Read(params)
        }
        "send-keys" => Operation::SendKeys(AgentSendKeysProjection::from_matches(matches)?),
        "rename" => Operation::Rename(AgentRenameProjection::from_matches(matches)?),
        "wait" => Operation::Wait(AgentWaitProjection::from_matches(matches)?),
        "prompt" => {
            let mut params = AgentPromptProjection::from_matches(matches)?;
            if params.wait.is_some() {
                params.wait = Some(AgentPromptWaitProjection::from_matches(matches)?);
            }
            Operation::Prompt(params)
        }
        "start" => Operation::Start(AgentStartProjection::from_matches(matches)?),
        "attach" => Operation::Attach(AttachProjection::from_matches(matches)?),
        "explain" => Operation::Explain(ExplainProjection::from_matches(matches)?),
        _ => return Err(ParseError::Usage(format!("unknown agent command: {name}"))),
    })
}

#[cfg(test)]
mod choice_tests {
    #[test]
    fn agent_statuses_cover_every_api_value() {
        crate::cli::projection::assert_choices_cover_api_enum(super::STATUSES);
    }
}
