//! Random input tests (8.2): random Typst pages, and damaged copies of real
//! ones, must never crash typeset. A page that compiles must give HTML a browser
//! reads the same way, and the same HTML every time.
//!
//! `PROPTEST_CASES=2000 cargo test --test random` runs more cases.

mod generate;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};

use generate::{damaged, page};
use proptest::prelude::*;
use typeset_typst::{Compiled, Environment, EnvironmentOptions, PackageOptions};

/// One environment for all cases; each case gets its own file.
fn env() -> &'static (Environment, PathBuf) {
    static ENV: OnceLock<(Environment, PathBuf)> = OnceLock::new();
    ENV.get_or_init(|| {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("random");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let mut options = EnvironmentOptions::new(&dir);
        options.font_dirs = vec![];
        options.packages = PackageOptions {
            dirs: vec![],
            cache: None,
            online: false,
        };
        options.now = Some(0);
        (Environment::new(&options).unwrap(), dir)
    })
}

/// What a compilation produced, for comparing two runs.
fn outcome(compiled: &Compiled) -> String {
    let mut out = match &compiled.output {
        Ok(page) => typeset_html::serialize(&page.body),
        Err(errors) => format!("{errors:?}"),
    };
    out.push_str(&format!("{:?}", compiled.warnings));
    out
}

/// Compiles on a thread with the stack `typeset build` gives its threads.
fn compile(env: &Environment, name: &str) -> Compiled {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn_scoped(scope, || env.compile_page(Path::new(name)))
            .unwrap()
            .join()
            .unwrap()
    })
}

/// Compiles `source` and checks the properties.
fn check(source: &str) -> Result<(), TestCaseError> {
    static CASE: AtomicUsize = AtomicUsize::new(0);
    let (env, dir) = env();
    let name = format!(
        "{}-{}.typ",
        std::thread::current().name().unwrap_or("case"),
        CASE.fetch_add(1, Ordering::Relaxed)
    );
    fs::write(dir.join(&name), source).unwrap();

    let compiled = compile(env, &name);
    if let Err(errors) = &compiled.output {
        for error in errors {
            prop_assert!(
                !error.message.starts_with("typeset crashed"),
                "{}\n--- source:\n{source}",
                error.message
            );
        }
    }
    // `raw-html` is written as given: its HTML is the page author's.
    if let Ok(page) = &compiled.output
        && !source.contains("raw-html")
    {
        let html = typeset_html::serialize(&page.body);
        let parsed = scraper::Html::parse_fragment(&html);
        prop_assert!(
            parsed.errors.is_empty(),
            "HTML parse errors {:?}\n{html}\n--- source:\n{source}",
            parsed.errors
        );
        let reserialized = parsed.root_element().inner_html();
        prop_assert_eq!(
            reserialized,
            html.replace('\u{a0}', "&nbsp;"),
            "browsers would build a different DOM\n--- source:\n{}",
            source
        );
    }

    // Again, without Typst's caches: the same result.
    comemo::evict(0);
    let again = compile(env, &name);
    prop_assert_eq!(outcome(&compiled), outcome(&again), "source:\n{}", source);
    Ok(())
}

proptest! {
    #[test]
    fn random_pages(source in page()) {
        check(&source)?;
    }

    #[test]
    fn damaged_pages(source in damaged()) {
        check(&source)?;
    }
}
