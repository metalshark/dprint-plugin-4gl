//! Deeply nested input must not overflow the stack: the parser stops descending at a fixed depth and turns the rest of
//! the line into a bogus node, and a chain that builds a left nested tree in a loop stops at the tree depth limit of
//! `biome_parser`. Every case runs on a small stack (512 KB for a nesting case, the 2 MB of a spawned thread for a long
//! chain), far below what a deep recursion needs.
//!
//! Each case asserts properties, not recovery counts: the parse finishes, the tree is lossless and keeps the parse
//! invariants, there is at most one diagnostic per line (the parser returns every diagnostic, so the bound is its own), and past the limit there is at least one bogus node (under it,
//! no diagnostic). A stack overflow aborts the whole process, so every case runs once in a child process: raising a
//! limit fails that one named test instead of aborting the binary. Exact recovery counts are not pinned: an improvement
//! in recovery is not a failure.

mod invariants;

use biome_rowan::SyntaxKind;
use std::process::Command;

const CHILD: &str = "L4G_DEPTH_CHILD";
const SMALL: usize = 512 * 1024;
const SPAWNED: usize = 2 * 1024 * 1024;
const LONG: usize = 50_000;

#[derive(Clone, Copy, PartialEq)]
enum Expect {
    /// Past the limit: at least one bogus node.
    Recovery,
    /// Under the limit, or a shape that is valid at any length: no diagnostic.
    Clean,
}

struct Case {
    name: &'static str,
    stack: usize,
    expect: Expect,
    source: fn() -> String,
}

macro_rules! cases {
    ($($name:ident, $stack:expr, $expect:ident, $source:expr;)*) => {
        const CASES: &[Case] = &[$(Case {
            name: stringify!($name),
            stack: $stack,
            expect: Expect::$expect,
            source: || $source,
        }),*];
        $(
            #[test]
            fn $name() {
                run(stringify!($name));
            }
        )*
    };
}

cases! {
    nested_parentheses, SMALL, Recovery, format!("X = {}", "(".repeat(100_000));
    nested_calls, SMALL, Recovery, format!("X = {}", "f(".repeat(20_000));
    nested_func_calls, SMALL, Recovery, format!("X = {}", "func A.B(".repeat(20_000));
    nested_not, SMALL, Recovery, format!("X = {}1", "Not ".repeat(100_000));
    nested_if, SMALL, Recovery, "If 1\n".repeat(20_000);
    nested_one_line_if, SMALL, Recovery, format!("{}X = 1", "If 1 Then ".repeat(20_000));
    nested_subprog_and_loops, SMALL, Recovery, ["For I = 1 To 2\n", "While 1\n", "Case 1\n", "Repeat\n"]
        .iter()
        .cycle()
        .take(10_000)
        .copied()
        .collect::<String>();
    // A run of `-`, `+` and `!` is read in a loop; past the nesting limit it is one bogus expression.
    prefix_operator_runs, SMALL, Recovery, format!("X = {}1", "-".repeat(100_000));
    if_under_the_limit, SMALL, Clean, format!("{}X = 1\n{}", "If 1\n".repeat(150), "Endif\n".repeat(150));
    parentheses_under_the_limit, SMALL, Clean, format!("X = {}1{}", "(".repeat(150), ")".repeat(150));
    chain_or, SPAWNED, Recovery, format!("X = 1{}", " Or 1".repeat(LONG));
    chain_and, SPAWNED, Recovery, format!("X = 1{}", " And 1".repeat(LONG));
    chain_compare, SPAWNED, Recovery, format!("X = 1{}", " = 1".repeat(LONG));
    chain_add, SPAWNED, Recovery, format!("X = 1{}", " + 1".repeat(LONG));
    chain_multiply, SPAWNED, Recovery, format!("X = 1{}", " * 1".repeat(LONG));
    chain_power, SPAWNED, Recovery, format!("X = 1{}", " ^ 1".repeat(LONG));
    chain_at_the_limit, SMALL, Clean, format!("X = 1{}", " + 1".repeat(200));
    chain_over_the_limit, SMALL, Recovery, format!("X = 1{}", " + 1".repeat(201));
    chain_or_at_the_limit, SMALL, Clean, format!("X = 1{}", " Or 1".repeat(200));
    chain_or_over_the_limit, SMALL, Recovery, format!("X = 1{}", " Or 1".repeat(201));
    chain_in_parentheses_over_the_limit, SMALL, Recovery, format!("X = (1{})", " - 1".repeat(300));
    chain_member, SPAWNED, Recovery, format!("X = A{}", ".B".repeat(LONG));
    chain_index, SPAWNED, Recovery, format!("X = A{}", ".B(1)".repeat(LONG));
    chain_not, SPAWNED, Recovery, format!("X = {}1", "Not ".repeat(LONG));
    chain_key, SPAWNED, Recovery, format!("For I = A{} To 2\nNext I\n", " - A".repeat(LONG));
    chain_else_if, SPAWNED, Recovery, format!("If 1\nElse If 1\n{}Endif\n", "Else If 1\n".repeat(LONG));
    chain_when, SPAWNED, Clean, format!("Case 1\n{}Endcase\n", "When 1\n".repeat(LONG));
    chain_dynamic_func, SPAWNED, Recovery, format!("X = {}A", "func =".repeat(LONG));
}

/// Parses the case on a thread with its stack and checks the properties.
fn parse_case(case: &Case) {
    let source = (case.source)();
    let expect = case.expect;
    let name = case.name;
    std::thread::Builder::new()
        .stack_size(case.stack)
        .spawn(move || {
            let parsed = invariants::check(&source, &|| name.to_string());
            let bogus = parsed
                .syntax()
                .descendants()
                .filter(|node| node.kind().is_bogus())
                .count();
            match expect {
                Expect::Recovery => assert!(bogus > 0, "{name}: no bogus node past the limit"),
                Expect::Clean => assert!(
                    parsed.diagnostics().is_empty() && bogus == 0,
                    "{name}: expected a clean parse"
                ),
            }
            // The parser returns every diagnostic it makes (nothing caps the list), so this bounds the parser itself:
            // the depth limit reports once per excursion, and one mistake never costs more than a diagnostic per line,
            // however deep the input.
            let lines = source.lines().count() + 1;
            assert!(
                parsed.diagnostics().len() <= lines,
                "{name}: {} diagnostics for {lines} lines",
                parsed.diagnostics().len()
            );
        })
        .expect("the thread starts")
        .join()
        .expect("the parser must not overflow the stack")
}

/// Runs the case in a child process (this test binary, filtered to the one test). The child recognises itself by the
/// environment variable and parses in process.
fn in_child(name: &str) -> Result<(), String> {
    let output = Command::new(std::env::current_exe().expect("the test binary"))
        .args([name, "--exact", "--nocapture", "--test-threads=1"])
        .env(CHILD, "1")
        .output()
        .expect("the child starts");
    if !output.status.success() {
        return Err(format!(
            "{name} failed in a child process ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
                .lines()
                .rev()
                .take(6)
                .collect::<Vec<_>>()
                .join(" | ")
        ));
    }
    Ok(())
}

fn run(name: &str) {
    if std::env::var_os(CHILD).is_some() {
        let case = CASES.iter().find(|case| case.name == name).expect("a case");
        parse_case(case);
    } else if let Err(message) = in_child(name) {
        panic!("{message}");
    }
}
