//! `typeset doctor`: checks the site and the machine without compiling pages,
//! and explains what is wrong.

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use anstyle::{AnsiColor, Style};
use typeset_site::doctor::{Level, examine};
use typeset_site::output::DEFAULT_OUT_DIR;
use typeset_site::{LoadOptions, SiteOptions};

use crate::{EXIT_FAILED, report};

#[derive(Debug, clap::Args)]
pub(crate) struct DoctorArgs {
    /// The site folder (with `site.toml`). Defaults to the current directory.
    #[arg(long)]
    root: Option<PathBuf>,

    /// Configuration profile: `[env.<name>]` in `site.toml`.
    /// Defaults to `TYPESET_ENV`, then `production`.
    #[arg(long)]
    env: Option<String>,

    /// The output folder, relative to the site folder.
    #[arg(long, default_value = DEFAULT_OUT_DIR)]
    out: PathBuf,
}

pub(crate) fn run(args: &DoctorArgs) -> ExitCode {
    let root = match crate::root(args.root.as_ref()) {
        Ok(root) => root,
        Err(message) => return report::setup_error(&message),
    };
    let options = SiteOptions {
        config: LoadOptions {
            profile: args.env.clone(),
            default_profile: "production".into(),
            vars: std::env::vars().collect(),
            overrides: Vec::new(),
            unsaved: None,
        },
        offline: true,
        ..SiteOptions::default()
    };
    let report = examine(&root, &options, &args.out);
    let count = |level| report.iter().filter(|it| it.level == level).count();

    let mut out = format!(
        "typeset {} (Typst {}) in {}\n\n",
        env!("CARGO_PKG_VERSION"),
        typeset_typst::TYPST_VERSION,
        root.display()
    );
    let width = report.iter().map(|f| f.topic.len()).max().unwrap_or(0);
    for finding in &report {
        let (label, style) = match finding.level {
            Level::Ok => ("ok", AnsiColor::Green.on_default()),
            Level::Warning => ("warning", AnsiColor::Yellow.on_default().bold()),
            Level::Error => ("error", AnsiColor::Red.on_default().bold()),
        };
        let bold = Style::new().bold();
        // Continuation lines line up with the message.
        let indent = " ".repeat(width + 13);
        let message = finding.message.replace('\n', &format!("\n{indent}"));
        out += &format!(
            "  {style}{label:<7}{style:#}  {bold}{:<width$}{bold:#}  {message}\n",
            finding.topic
        );
    }
    let (errors, warnings) = (count(Level::Error), count(Level::Warning));
    out += &if errors + warnings == 0 {
        "\nno problems found; `typeset check` compiles every page\n".to_owned()
    } else {
        format!(
            "\n{}, {}\n",
            plural(errors, "error", "errors"),
            plural(warnings, "warning", "warnings")
        )
    };
    let _ = anstream::stdout().lock().write_all(out.as_bytes());
    if errors > 0 {
        ExitCode::from(EXIT_FAILED)
    } else {
        ExitCode::SUCCESS
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}
