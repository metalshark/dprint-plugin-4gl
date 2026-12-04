//! The option matrix, run in the repository: every spec input is formatted under every pass below and must keep the
//! formatter guarantees (idempotent, output parses as the input did, tree, tokens and comments survive). An option
//! bug that no spec's own `options.json` exercises fails here without the external corpus.

#[path = "common/files.rs"]
mod files;
#[path = "common/guarantees.rs"]
mod guarantees;
#[path = "common/passes.rs"]
mod passes;

use std::path::Path;

#[test]
fn every_spec_input_keeps_the_guarantees_under_every_option_pass() {
    let specs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/specs/l4g");
    let inputs = files::collect_src(&specs);
    let passes = passes::option_passes();
    assert!(
        !inputs.is_empty(),
        "no spec inputs under {}",
        specs.display()
    );
    for file in &inputs {
        let input = std::fs::read_to_string(file).expect("readable spec file");
        for (name, options) in &passes {
            let context = format!("{} under {name}", file.display());
            guarantees::check_guarantees(options, false, &input, &context);
        }
    }
}
