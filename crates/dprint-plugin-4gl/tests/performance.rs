//! Run with cargo test --release -p dprint-plugin-4gl --test performance -- --ignored --nocapture.
//! Compare the medians on the same machine. CI does not assert wall-clock thresholds.

use biome_plugin_types::{ByteRange, LintRequest};
use dprint_plugin_4gl::{
  lint::{LintInput, fix_text, lint_text},
  linter::LinterSettings,
};
use std::fmt::Write;
use std::time::{Duration, Instant};

fn measure(name: &str, size: usize, mut run: impl FnMut()) {
  let mut samples = [Duration::ZERO; 5];
  for sample in &mut samples {
    let start = Instant::now();
    run();
    *sample = start.elapsed();
  }
  samples.sort_unstable();
  println!("{name} ({size}): {:?}", samples[2]);
}

#[test]
#[ignore = "native release benchmark"]
fn lint_scaling() {
  for n in [250, 500, 1000, 2000] {
    let mut locals = String::from("Subprog SAMPLE\n");
    let mut handlers = locals.clone();
    for i in 0..n {
      writeln!(locals, "Local Integer VAR{i}").unwrap();
      writeln!(handlers, "Onerrgo $FAIL{i}").unwrap();
    }
    for i in 0..n {
      writeln!(handlers, "$FAIL{i}\nReturn").unwrap();
    }
    locals.push_str("End\n");
    handlers.push_str("End\n");
    let input = LintInput {
      text: &locals,
      path: "sample.src",
      settings: &LinterSettings::default(),
      is_cancelled: &|| false,
    };
    let unused = LintRequest::new(1).with_only(vec!["style/noUnusedLocals".into()]);
    let range = unused
      .clone()
      .with_ranges(vec![ByteRange::new(0, 2).unwrap()])
      .with_actions(true)
      .with_max_diagnostics(10);
    measure("excluded actions", n, || {
      assert!(lint_text(&range, &input).unwrap().diagnostics.is_empty());
    });
    measure("unchanged fix", n, || {
      let (text, analysis) = fix_text(&unused, &input).unwrap();
      assert!(text.is_none());
      assert_eq!(analysis.diagnostics.len(), n);
    });
    let input = LintInput {
      text: &handlers,
      ..input
    };
    let swallowed = LintRequest::new(1).with_only(vec!["suspicious/noSwallowedError".into()]);
    measure("distinct handlers", n, || {
      assert_eq!(lint_text(&swallowed, &input).unwrap().diagnostics.len(), n);
    });
  }
}
