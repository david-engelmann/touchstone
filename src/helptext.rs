//! The help and usage texts, captured from the
//! Python's argparse at the default width and
//! pinned here; the parser prints them verbatim.

/// The help text printed for `touchstone` with no subcommand.
pub const TOP_HELP: &str = "usage: touchstone [-h] {open,result,close,list,show,check} ...\n\npositional arguments:\n  {open,result,close,list,show,check}\n    open                open an experiment\n    result              record a result\n    close               close with a verdict\n    list                every experiment\n    show                one experiment\n    check               name every defect\n\noptions:\n  -h, --help            show this help message and exit\n";
/// The usage line printed for `touchstone` with no subcommand.
pub const TOP_USAGE: &str = "usage: touchstone [-h] {open,result,close,list,show,check} ...";

/// The help text printed for `touchstone open`.
pub const OPEN_HELP: &str = "usage: touchstone open [-h] --source SOURCE --proposal PROPOSAL --baseline\n                       BASELINE --measures MEASURES --judged JUDGED\n                       [--margin MARGIN] --at AT\n                       registry experiment\n\npositional arguments:\n  registry\n  experiment\n\noptions:\n  -h, --help           show this help message and exit\n  --source SOURCE\n  --proposal PROPOSAL\n  --baseline BASELINE\n  --measures MEASURES\n  --judged JUDGED\n  --margin MARGIN\n  --at AT\n";
/// The usage line printed for `touchstone open`.
pub const OPEN_USAGE: &str = "usage: touchstone open [-h] --source SOURCE --proposal PROPOSAL --baseline\n                       BASELINE --measures MEASURES --judged JUDGED\n                       [--margin MARGIN] --at AT\n                       registry experiment";

/// The help text printed for `touchstone result`.
pub const RESULT_HELP: &str = "usage: touchstone result [-h] --measures MEASURES --at AT registry experiment\n\npositional arguments:\n  registry\n  experiment\n\noptions:\n  -h, --help           show this help message and exit\n  --measures MEASURES\n  --at AT\n";
/// The usage line printed for `touchstone result`.
pub const RESULT_USAGE: &str =
    "usage: touchstone result [-h] --measures MEASURES --at AT registry experiment";

/// The help text printed for `touchstone close`.
pub const CLOSE_HELP: &str = "usage: touchstone close [-h] --verdict VERDICT --rationale RATIONALE --at AT\n                        [--successor SUCCESSOR] [--judge JUDGE]\n                        registry experiment\n\npositional arguments:\n  registry\n  experiment\n\noptions:\n  -h, --help            show this help message and exit\n  --verdict VERDICT\n  --rationale RATIONALE\n  --at AT\n  --successor SUCCESSOR\n  --judge JUDGE\n";
/// The usage line printed for `touchstone close`.
pub const CLOSE_USAGE: &str = "usage: touchstone close [-h] --verdict VERDICT --rationale RATIONALE --at AT\n                        [--successor SUCCESSOR] [--judge JUDGE]\n                        registry experiment";

/// The help text printed for `touchstone list`.
pub const LIST_HELP: &str = "usage: touchstone list [-h] [-o OUTPUT] registry\n\npositional arguments:\n  registry\n\noptions:\n  -h, --help            show this help message and exit\n  -o OUTPUT, --output OUTPUT\n";
/// The usage line printed for `touchstone list`.
pub const LIST_USAGE: &str = "usage: touchstone list [-h] [-o OUTPUT] registry";

/// The help text printed for `touchstone show`.
pub const SHOW_HELP: &str = "usage: touchstone show [-h] [-o OUTPUT] registry experiment\n\npositional arguments:\n  registry\n  experiment\n\noptions:\n  -h, --help            show this help message and exit\n  -o OUTPUT, --output OUTPUT\n";
/// The usage line printed for `touchstone show`.
pub const SHOW_USAGE: &str = "usage: touchstone show [-h] [-o OUTPUT] registry experiment";

/// The help text printed for `touchstone check`.
pub const CHECK_HELP: &str = "usage: touchstone check [-h] registry\n\npositional arguments:\n  registry\n\noptions:\n  -h, --help  show this help message and exit\n";
/// The usage line printed for `touchstone check`.
pub const CHECK_USAGE: &str = "usage: touchstone check [-h] registry";
