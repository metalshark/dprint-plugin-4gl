//! Run with cargo test --release -p dprint-plugin-4gl --test performance -- --ignored --nocapture.
//! Compare the medians on the same machine. CI does not assert wall-clock thresholds.

use biome_plugin_sdk::types::{AnalysisCategory, ByteRange, FixMode, LintRequest};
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
    let many = range.clone().with_ranges(vec![ByteRange::new(0, 2).unwrap(); n]);
    measure("many excluded ranges", n, || {
      assert!(lint_text(&many, &input).unwrap().diagnostics.is_empty());
    });
    let all = unused.clone().with_actions(true).with_max_diagnostics(2000);
    measure("all suppression actions", n, || {
      let analysis = lint_text(&all, &input).unwrap();
      assert_eq!(analysis.diagnostics.len(), n);
      assert!(
        analysis
          .diagnostics
          .iter()
          .all(|diagnostic| diagnostic.actions.len() == 2)
      );
    });
    let single_line = locals
      .replace("\nLocal Integer ", ", ")
      .replacen(", ", "\nLocal Integer ", 1);
    let single_input = LintInput {
      text: &single_line,
      ..input
    };
    measure("same line actions", n, || {
      assert_eq!(lint_text(&all, &single_input).unwrap().diagnostics.len(), n);
    });
    let suppress_line = unused
      .clone()
      .with_fix_mode(FixMode::Suppressions)
      .with_suppression_reason("reviewed");
    measure("same line suppressions", n, || {
      let (text, analysis) = fix_text(&suppress_line, &single_input).unwrap();
      assert_eq!(text.unwrap().matches("# biome-ignore").count(), 1);
      assert!(analysis.diagnostics.is_empty());
    });
    measure("unchanged fix", n, || {
      let (text, analysis) = fix_text(&unused, &input).unwrap();
      assert!(text.is_none());
      assert_eq!(analysis.diagnostics.len(), n);
    });
    let mut scopes = String::new();
    for i in 0..n {
      writeln!(scopes, "Subprog S{i}\nLocal Integer COUNT{i:04}\nCOUOTHER = 1\nEnd").unwrap();
    }
    let spelling = LintRequest::new(1).with_only(vec!["suspicious/noMisspelledAssignment".into()]);
    let mut dense = String::from("Subprog SAMPLE\n");
    for i in 0..n {
      writeln!(dense, "Local Integer COUAAA{i:04}").unwrap();
    }
    dense.push_str("Local Integer COUZZZLAST\n");
    for i in 0..n {
      writeln!(dense, "COUZZZ{i:04} = 1").unwrap();
    }
    dense.push_str("COUZZZLASH = 1\nEnd\n");
    measure("late suggestion in one scope", n, || {
      assert_eq!(
        lint_text(&spelling, &LintInput { text: &dense, ..input })
          .unwrap()
          .diagnostics
          .len(),
        1
      );
    });
    measure("same prefix across units", n, || {
      assert!(
        lint_text(&spelling, &LintInput { text: &scopes, ..input })
          .unwrap()
          .diagnostics
          .is_empty()
      );
    });
    let mut suffixes = String::from("Subprog SAMPLE\nLocal Integer COUZZZZZZB\n");
    for i in 0..n {
      writeln!(suffixes, "Local Integer COU{i:04}AAA\nCOU{i:04}BBB = 1").unwrap();
    }
    suffixes.push_str("End\n");
    let suffix_input = LintInput {
      text: &suffixes,
      ..input
    };
    measure("late spelling mismatches", n, || {
      assert!(lint_text(&spelling, &suffix_input).unwrap().diagnostics.is_empty());
    });
    let shared = suffixes.replace("AAA\n", "AAAX\n").replace("BBB =", "BBBX =");
    measure("shared final character", n, || {
      assert!(
        lint_text(&spelling, &LintInput { text: &shared, ..input })
          .unwrap()
          .diagnostics
          .is_empty()
      );
    });
    let comments = "# Call LOGGER(1)\n".repeat(n) + "End\n";
    let request = LintRequest::new(1)
      .with_only(vec!["style/noCommentedCode".into()])
      .with_fix_mode(FixMode::Suppressions)
      .with_suppression_reason("reviewed");
    let actions = request.clone().with_actions(true);
    measure("comment actions", n, || {
      let result = lint_text(
        &actions,
        &LintInput {
          text: &comments,
          ..input
        },
      )
      .unwrap();
      assert_eq!(result.diagnostics.len(), n);
      assert!(result.diagnostics.iter().all(|d| d.actions.len() == 2));
    });
    measure("consecutive comments", n, || {
      let (fixed, analysis) = fix_text(
        &request,
        &LintInput {
          text: &comments,
          ..input
        },
      )
      .unwrap();
      assert!(analysis.diagnostics.is_empty());
      assert_eq!(fixed.unwrap().matches("# biome-ignore").count(), n);
    });
    let long_line = single_line.strip_prefix("Subprog SAMPLE\n").unwrap();
    let naming = LintRequest::new(1).with_only(vec!["style/useScriptNaming".into()]);
    measure("long first line", n, || {
      assert_eq!(
        lint_text(
          &naming,
          &LintInput {
            text: long_line,
            ..input
          }
        )
        .unwrap()
        .diagnostics
        .len(),
        2
      );
    });
    let suppress = spelling.with_fix_mode(FixMode::Suppressions);
    measure("unchanged suppression pass", n, || {
      let (fixed, analysis) = fix_text(&suppress, &suffix_input).unwrap();
      assert!(fixed.is_none() && analysis.diagnostics.is_empty());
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

#[test]
#[ignore = "native release benchmark"]
fn repeated_requests() {
  use dprint_plugin_4gl::{Configuration, format_text, linter::parse_linter};
  let names: Vec<_> = (0..256).map(|i| format!("FOLDER{i}")).collect();
  let value = serde_json::from_value(serde_json::json!({
    "rules": {"security": {"noHardCodedLocation": {"options": {"folderNames": names}}}}
  }))
  .unwrap();
  let (settings, issues) = parse_linter(&value);
  assert!(issues.is_empty());
  let request = LintRequest::new(1).with_only(vec!["security/noHardCodedLocation".into()]);
  let input = LintInput {
    text: "Subprog SAMPLE\nEnd\n",
    path: "sample.src",
    settings: &settings,
    is_cancelled: &|| false,
  };
  measure("configured files", 1000, || {
    for _ in 0..1000 {
      assert!(lint_text(&request, &input).unwrap().diagnostics.is_empty());
    }
  });
  let broken = "Subprog A(\n".repeat(5000);
  let syntax = LintRequest::new(1)
    .with_categories(vec![AnalysisCategory::Syntax])
    .with_max_diagnostics(1);
  measure("limited syntax diagnostics", 5000, || {
    let result = lint_text(&syntax, &LintInput { text: &broken, ..input }).unwrap();
    assert!(result.has_errors);
    assert_eq!(result.diagnostics.len(), 1);
  });
  let body = "A=1\n".repeat(5000);
  measure("format assignments", 5000, || {
    assert!(
      format_text(&body, &Configuration::default(), &|| false)
        .unwrap()
        .is_some()
    );
  });
  let mut text = String::from("Subprog SAMPLE\n");
  for i in 0..64 {
    writeln!(text, "Local Integer COUNT{i:03}").unwrap();
  }
  text.push_str(&"COUOTHER = 1\n".repeat(1000));
  text.push_str("End\n");
  let request = LintRequest::new(1).with_only(vec!["suspicious/noMisspelledAssignment".into()]);
  measure("near misses", 1000, || {
    assert!(
      lint_text(&request, &LintInput { text: &text, ..input })
        .unwrap()
        .diagnostics
        .is_empty()
    );
  });
}

#[test]
#[ignore = "native release benchmark"]
fn sql_or_columns() {
  let request = LintRequest::new(1).with_only(vec!["performance/noOrAcrossColumns".into()]);
  for distinct in [false, true] {
    let predicates = (0..300)
      .map(|i| format!("C{:03}=1", if distinct { i } else { 0 }))
      .collect::<Vec<_>>()
      .join(" or ");
    let text = format!(
      "Subprog SAMPLE\nLocal Char QUERY(4096)\nQUERY = \"select a from T where {predicates}\"\n{}End\n",
      "Execsql From \"5\" Sql QUERY\n".repeat(100)
    );
    let input = LintInput {
      text: &text,
      path: "sample.src",
      settings: &LinterSettings::default(),
      is_cancelled: &|| false,
    };
    let name = if distinct {
      "distinct OR columns"
    } else {
      "same OR column"
    };
    measure(name, 300, || {
      let analysis = lint_text(&request, &input).unwrap();
      assert_eq!(analysis.diagnostics.len(), if distinct { 100 } else { 0 });
    });
  }
}

#[test]
#[ignore = "native release benchmark"]
fn sql_qualifiers() {
  for n in [100, 400, 1600] {
    let mut query = String::from("select a from t where exists (select 1 from t z");
    for i in 0..n {
      write!(query, " join t x{i:04} on 1=1").unwrap();
    }
    query.push_str(" where 1=1");
    query.push_str(&format!(" and x{:04}.b=1", n - 1).repeat(n));
    let text =
      format!("Subprog SAMPLE\nLocal Char QUERY(4096)\nQUERY = \"{query})\"\nExecsql From \"5\" Sql QUERY\nEnd\n");
    let input = LintInput {
      text: &text,
      path: "sample.src",
      settings: &LinterSettings::default(),
      is_cancelled: &|| false,
    };
    for rule in ["performance/noCorrelatedSubquery", "security/noHardCodedSchema"] {
      let request = LintRequest::new(1).with_only(vec![rule.into()]);
      measure(rule, n, || {
        assert!(lint_text(&request, &input).unwrap().diagnostics.is_empty())
      });
    }
  }
}
