//! Tests of the semantic model on small synthetic scripts.

use crate::events::{Access, RefContext, SemanticEvent};
use crate::sql::PLACEHOLDER;
use crate::{
    Binding, BindingScope, L4gDeclKind, L4gUnitKind, Reference, SemanticModel, UnitId,
    semantic_model,
};
use biome_l4g_parser::parse_l4g;
use biome_l4g_syntax::L4gRoot;
use biome_l4g_syntax::syntax_ext::L4gTableAccess;
use biome_rowan::AstNode;

fn build(source: &str) -> SemanticModel {
    let parse = parse_l4g(source);
    assert!(
        parse.diagnostics().is_empty(),
        "fixture has diagnostics: {:?}",
        parse.diagnostics()
    );
    semantic_model(&L4gRoot::cast(parse.syntax()).expect("a root"))
}

fn unit_ids(model: &SemanticModel) -> impl Iterator<Item = UnitId> + use<> {
    (0..model.units().len()).map(UnitId)
}

/// The bindings declared in a unit.
fn bindings_in(model: &SemanticModel, unit: UnitId) -> impl Iterator<Item = &Binding> {
    model.bindings().iter().filter(move |b| b.unit == unit)
}

fn unresolved(model: &SemanticModel) -> impl Iterator<Item = &Reference> {
    model.references().iter().filter(|r| r.is_unresolved())
}

fn unit_named(model: &SemanticModel, name: &str) -> UnitId {
    unit_ids(model)
        .find(|id| model.units()[id.0].name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("no unit {name}"))
}

fn text_of(source: &str, range: biome_rowan::TextRange) -> String {
    source[usize::from(range.start())..usize::from(range.end())].to_string()
}

#[test]
fn declarations_and_references_per_unit() {
    let source = "\
Local Integer COUNT
Local Char TEXT(10)
COUNT = 1
TEXT = \"a\"
COUNT += 2
Subprog WORK(IN1)
  Value Integer IN1
  Local Integer TEMP
  TEMP = IN1 + COUNT
End
";
    let model = build(source);
    let main = UnitId(0);
    let work = unit_named(&model, "WORK");
    let main_names: Vec<&str> = bindings_in(&model, main).map(|b| b.name.as_str()).collect();
    assert_eq!(main_names, vec!["COUNT", "TEXT"]);
    // IN1 is declared once: the Value line binds to the parameter.
    let work_bindings: Vec<(&str, L4gDeclKind, Option<L4gDeclKind>)> = bindings_in(&model, work)
        .map(|b| (b.name.as_str(), b.kind, b.argument_mode))
        .collect();
    assert_eq!(
        work_bindings,
        vec![
            ("IN1", L4gDeclKind::Parameter, Some(L4gDeclKind::Value)),
            ("TEMP", L4gDeclKind::Local, None),
        ]
    );
    let in1 = bindings_in(&model, work).next().unwrap();
    assert_eq!(in1.ty.as_deref(), Some("integer"));
    assert_eq!(in1.scope, BindingScope::Unit);
    // A main-body name has its own scope value: every unit still sees it, but a rule can tell it from a `Global`.
    assert_eq!(
        bindings_in(&model, main).next().unwrap().scope,
        BindingScope::Script
    );

    let count = bindings_in(&model, main).next().unwrap();
    let accesses: Vec<Access> = model.references_of(count).map(|r| r.access).collect();
    // COUNT = 1 (write), COUNT += 2 (read and write), and the read in WORK through the script scope.
    assert_eq!(
        accesses,
        vec![Access::Write, Access::ReadWrite, Access::Read]
    );
    assert_eq!(unresolved(&model).count(), 0);
    assert!(!model.is_unread(count));
}

#[test]
fn unresolved_references_and_known_globals() {
    let source = "\
Local Integer N
N = MISSING + 1
If fstat = 0
  N = 2
Endif
Subprog ONE
  Local Integer INNER
End
Subprog TWO
  N = INNER
End
";
    let model = build(source);
    let unresolved: Vec<&str> = unresolved(&model).map(|r| r.name.as_str()).collect();
    // MISSING is undefined; INNER belongs to ONE and cannot be seen from TWO; fstat is a platform global.
    assert_eq!(unresolved, vec!["MISSING", "INNER"]);
    let known: Vec<&str> = model
        .references()
        .iter()
        .filter(|r| r.known_global)
        .map(|r| r.name.as_str())
        .collect();
    assert_eq!(known, vec!["FSTAT"]);
}

#[test]
fn a_global_line_inside_a_unit_is_visible_to_the_script() {
    let source = "Subprog ONE\n  Global Integer SHARED\nEnd\nSubprog TWO\n  SHARED = 1\nEnd\n";
    let model = build(source);
    assert_eq!(unresolved(&model).count(), 0);
    let shared = model
        .bindings()
        .iter()
        .find(|b| b.name == "SHARED")
        .unwrap();
    assert_eq!(shared.scope, BindingScope::File);
}

#[test]
fn a_label_body_reads_names_declared_further_down_the_main_body() {
    let source = "Gosub $SHOW\nEnd\n$SHOW\nLATER = 1\nReturn\nLocal Integer LATER\n";
    let model = build(source);
    // `Local Integer LATER` follows the label's Return, so it belongs to the main body and is file scope.
    assert_eq!(unresolved(&model).count(), 0);
}

#[test]
fn names_in_database_clauses_are_marked() {
    let source = "Local File TBLA [ABC]\nLocal Integer KEYV\nRead [ABC]KEY1 = KEYV Where COLX = KEYV\nOpeno COLY\n";
    let model = build(source);
    let rows: Vec<(&str, RefContext, bool)> = model
        .references()
        .iter()
        .map(|r| (r.name.as_str(), r.context, r.is_unresolved()))
        .collect();
    assert!(rows.contains(&("COLX", RefContext::DatabaseClause, true)));
    assert!(rows.contains(&("KEYV", RefContext::DatabaseClause, false)));
    assert!(rows.contains(&("COLY", RefContext::Command, true)));
}

#[test]
fn scope_codes_and_array_elements() {
    let source = "Local Integer ARR(5)\nLocal Char BUF(10)\n[L]ARR(2) = 3\nBUF = left$(BUF, 2)\nARR(1) = ARR(2)\n";
    let model = build(source);
    assert_eq!(unresolved(&model).count(), 0);
    let first = model
        .references()
        .iter()
        .find(|r| r.scope_code == Some('L'))
        .unwrap();
    assert_eq!(first.name, "ARR");
    // `left$` is a built-in function, not a variable.
    assert!(model.references().iter().all(|r| r.name != "LEFT$"));
}

#[test]
fn a_for_loop_variable_is_written() {
    let source = "Local Integer I, J\nFor I = 1 To 3\n  J = I\nNext\n";
    let model = build(source);
    let access = |name: &str| -> Vec<Access> {
        model
            .references()
            .iter()
            .filter(|r| r.name == name)
            .map(|r| r.access)
            .collect()
    };
    assert_eq!(access("I"), vec![Access::Write, Access::Read]);
    assert_eq!(access("J"), vec![Access::Write]);
}

#[test]
fn aliases_map_to_the_table_declared_nearest_before_the_use() {
    let source = "\
Local File TBLA [ABC]
Local File TBLB [DEF]
Read [ABC]KEY1 = 1
Local File TBLC [ABC]
Local File = DYN [GHI]
Link [F:ABC] With [F:DEF]KEY = X As [LNK]
Read [ABC]KEY1 = 2
";
    let model = build(source);
    let offset = |text: &str, nth: usize| {
        let index = source.match_indices(text).nth(nth).expect("text present").0;
        biome_rowan::TextSize::from(u32::try_from(index).expect("small"))
    };
    let main = UnitId(0);
    // The first read sees TBLA, the second TBLC; any case of the name finds it.
    assert_eq!(
        model
            .alias_at(main, offset("Read [ABC]", 0), "abc")
            .and_then(|a| a.resolved.as_ref())
            .unwrap()
            .tables,
        vec!["TBLA"]
    );
    assert_eq!(
        model
            .alias_at(main, offset("Read [ABC]", 1), "ABC")
            .and_then(|a| a.resolved.as_ref())
            .unwrap()
            .tables,
        vec!["TBLC"]
    );
    let reads: Vec<Option<Vec<String>>> = model
        .table_accesses()
        .iter()
        .map(|a| a.table.as_ref().map(|t| t.tables.clone()))
        .collect();
    assert_eq!(
        reads,
        vec![
            Some(vec!["TBLA".to_string()]),
            Some(vec!["TBLC".to_string()])
        ]
    );
    // The link combines the aliases as they stand where it is written.
    let link = model.aliases().iter().find(|a| a.name == "LNK").unwrap();
    assert_eq!(link.resolved.as_ref().unwrap().tables, vec!["TBLC", "TBLB"]);
    // A dynamic table is declared but unknown.
    let ghi = model.aliases().iter().find(|a| a.name == "GHI").unwrap();
    assert!(ghi.resolved.is_none());
    assert_eq!(model.aliases().len(), 5);
}

#[test]
fn an_alias_is_found_by_a_label_through_its_callers() {
    let source = "\
Subprog FIRST
  Local File TBLA [ALI]
  Gosub $SHOW
  Return
End
$SHOW
  Read [ALI]KEY1 = 1
Return
";
    let model = build(source);
    assert_eq!(alias_tables(&model, L4gTableAccess::Read), vec!["TBLA"]);
    let show = unit_named(&model, "SHOW");
    assert!(model.alias_at(show, 0.into(), "ali").is_some());
}

#[test]
fn a_main_body_alias_reaches_every_unit() {
    let source = "\
Local File TBLA [ALI]
Subprog FIRST
  Read [ALI]KEY1 = 1
End
";
    let model = build(source);
    assert_eq!(alias_tables(&model, L4gTableAccess::Read), vec!["TBLA"]);
}

#[test]
fn table_reads_and_writes_come_from_statements_and_sql() {
    let source = "\
Local File TBLA [ABC]
Local File TBLB [DEF]
Local File TBLC [GHI]
Read [ABC]KEY1 = 1
Update [DEF] With C = 1 Where K = 2
Execsql From \"5\" Sql \"delete from OTHERT where a = 1\"
For [GHI]KEY1 = 1
Next
Deletebykey [GHI]KEY1 = 2
";
    let model = build(source);
    assert_eq!(
        alias_tables(&model, L4gTableAccess::Read),
        vec!["TBLA", "TBLC"]
    );
    assert_eq!(
        alias_tables(&model, L4gTableAccess::Write),
        vec!["TBLB", "TBLC"]
    );
    let facts = &model.sql_statements()[0].facts;
    assert_eq!(facts.read_tables, vec!["OTHERT"]);
    assert_eq!(facts.write_tables, vec!["OTHERT"]);
    let verbs: Vec<&str> = model
        .table_accesses()
        .iter()
        .map(|a| a.verb.as_str())
        .collect();
    assert_eq!(verbs, vec!["read", "update", "for", "deletebykey"]);
    assert_eq!(unknown_tables(&model), 0);
}

#[test]
fn an_access_through_an_undeclared_alias_has_an_unknown_table() {
    let model = build("Read [UNK]KEY1 = 1\n");
    assert_eq!(unknown_tables(&model), 1);
    assert!(alias_tables(&model, L4gTableAccess::Read).is_empty());
}

#[test]
fn field_uses_skip_the_statement_alias_and_the_link_keys() {
    let source = "Local File TBLA [ABC]\nLocal File TBLB [DEF]\nLocal Integer N\nRead [ABC]KEY1 = 1\nN = [ABC]FIELD1\n[DEF]FIELD2 = N\nLink [F:ABC] With [F:DEF]KEY = N As [LNK]\n";
    let model = build(source);
    let uses: Vec<(String, Access)> = model
        .events()
        .iter()
        .filter_map(|e| match e {
            SemanticEvent::FieldUse(f) => Some((f.field.clone(), f.access)),
            _ => None,
        })
        .collect();
    assert_eq!(
        uses,
        vec![
            ("FIELD1".to_string(), Access::Read),
            ("FIELD2".to_string(), Access::Write)
        ]
    );
}

#[test]
fn labels_calls_and_reachability() {
    let source = "\
Gosub $SHOW
Call HELPER
Call ELSEWHERE From OTHER
Gosub $NOWHERE
End
$SHOW
Return
$ORPHAN
Return
Subprog HELPER
End
";
    let model = build(source);
    let labels: Vec<&str> = model.labels().iter().map(|l| l.name.as_str()).collect();
    assert_eq!(labels, vec!["SHOW", "ORPHAN"]);
    assert!(model.label_from(UnitId(0), "$show").is_some());
    assert_eq!(model.calls().len(), 4);
    let resolved: Vec<Option<UnitId>> = model
        .calls()
        .iter()
        .map(|c| model.resolve_call(c))
        .collect();
    assert_eq!(resolved[0], Some(unit_named(&model, "SHOW")));
    assert_eq!(resolved[1], Some(unit_named(&model, "HELPER")));
    assert_eq!(resolved[2], None);
    assert_eq!(resolved[3], None);
    // The call to another script is not local; the jump to a missing label is.
    let unresolved: Vec<&str> = model
        .unresolved_calls()
        .map(|c| c.callee.name.as_str())
        .collect();
    assert_eq!(unresolved, vec!["NOWHERE"]);
}

#[test]
fn transactions_and_table_accesses_are_events_in_source_order() {
    let source = "\
Local File TBLA [ABC]
Trbegin [ABC]
Read [ABC]KEY1 = 1
If fstat = 0
  While 1 = 0
  Wend
Endif
Commit
Rollback
";
    let model = build(source);
    let names: Vec<&str> = model
        .events()
        .iter()
        .filter_map(|e| match e {
            SemanticEvent::Transaction(_) => Some("transaction"),
            SemanticEvent::TableAccess(_) => Some("access"),
            _ => None,
        })
        .collect();
    assert_eq!(
        names,
        vec!["transaction", "access", "transaction", "transaction"]
    );
}

#[test]
fn each_unit_owns_its_events() {
    let model = build("Local Integer N\nSubprog ONE\n  N = 1\nEnd\n");
    let one = unit_named(&model, "ONE");
    let assignments = model
        .unit_events(one)
        .iter()
        .filter(|e| matches!(e, SemanticEvent::Assignment(_)))
        .count();
    assert_eq!(assignments, 1);
    let main_assignments = model
        .unit_events(UnitId(0))
        .iter()
        .filter(|e| matches!(e, SemanticEvent::Assignment(_)))
        .count();
    assert_eq!(main_assignments, 0);
    assert_eq!(
        model.references().iter().filter(|r| r.unit == one).count(),
        1
    );
}

// ---------------------------------------------------------------------------------------------------------------------
// SQL
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn sql_from_a_literal() {
    let model = build("Execsql From \"5\" Sql \"select a from TBLX where b = 1\"\n");
    let sql = &model.sql_statements()[0];
    assert_eq!(sql.text, "select a from TBLX where b = 1");
    assert_eq!(sql.facts.read_tables, vec!["TBLX"]);
    assert_eq!(sql.from.as_deref(), Some("5"));
    assert!(sql.variable.is_none());
    assert!(!sql.marked);
}

#[test]
fn sql_assembled_from_a_variable_with_placeholders() {
    let source = "\
Local Char SQLTEXT(200)
Local Char FILTER1(20)
SQLTEXT = \"select a from TBLX where b = '\"
SQLTEXT = SQLTEXT + FILTER1 + \"'\"
Execsql From \"5\" Sql SQLTEXT
";
    let model = build(source);
    let sql = &model.sql_statements()[0];
    assert_eq!(sql.variable.as_deref(), Some("SQLTEXT"));
    // The leading SQLTEXT of the second assignment is a continuation, not a piece.
    assert_eq!(
        sql.text,
        format!("select a from TBLX where b = '  {PLACEHOLDER} '")
    );
    assert_eq!(sql.facts.read_tables, vec!["TBLX"]);
    assert!(sql.tokens.balanced);
    let kinds: Vec<&str> = sql
        .pieces
        .iter()
        .map(|p| match p.kind {
            crate::assembly::SqlPieceKind::Literal { .. } => "literal",
            crate::assembly::SqlPieceKind::Placeholder { .. } => "placeholder",
            crate::assembly::SqlPieceKind::Separator => "separator",
        })
        .collect();
    assert_eq!(
        kinds,
        vec!["literal", "separator", "placeholder", "literal"]
    );
}

#[test]
fn a_reassignment_between_two_statements_starts_the_second_text_afresh() {
    let source = "\
Local Char SQLTEXT(200)
SQLTEXT = \"select a from TBLA\"
Execsql From \"5\" Sql SQLTEXT
SQLTEXT = \"delete from TBLB\"
SQLTEXT += \" where b = 1\"
Execsql From \"5\" Sql SQLTEXT
SQLTEXT = \"update TBLC set a = 1\"
";
    let model = build(source);
    let texts: Vec<&str> = model
        .sql_statements()
        .iter()
        .map(|s| s.text.as_str())
        .collect();
    assert_eq!(
        texts,
        vec!["select a from TBLA", "delete from TBLB  where b = 1"]
    );
}

#[test]
fn each_element_of_an_array_adds_to_the_text() {
    let source = "\
Local Char SQLTEXT(200)(1..2)
SQLTEXT(1) = \"select a \"
SQLTEXT(2) = \"from TBLA\"
Execsql From \"5\" Sql SQLTEXT(1..2)
";
    let model = build(source);
    assert_eq!(model.sql_statements()[0].text, "select a  from TBLA");
}

#[test]
fn the_same_variable_in_another_unit_is_not_part_of_the_text() {
    let source = "\
Subprog FIRST
  Local Char SQLTEXT(200)
  SQLTEXT = \"select a from TBLA\"
End
Subprog SECOND
  Local Char SQLTEXT(200)
  SQLTEXT = \"select b from TBLB\"
  Gosub RUN
  Return
  $RUN
  Execsql From \"5\" Sql SQLTEXT
  Return
End
";
    let model = build(source);
    let sql = &model.sql_statements()[0];
    // The label belongs to SECOND, so it sees SECOND's assignment and not FIRST's.
    assert_eq!(sql.text, "select b from TBLB");
    assert_eq!(sql.facts.read_tables, vec!["TBLB"]);
}

/// The model of a script with many program units, labels, aliases, assignments and `Execsql` statements builds in time
/// close to linear in its size: a quadratic pass would take minutes at this size. The bound is generous, and the size is
/// smaller in a debug build.
#[test]
fn a_large_script_builds_in_linear_time() {
    let units = if cfg!(debug_assertions) {
        2_000
    } else {
        20_000
    };
    let mut source = String::new();
    for index in 0..units {
        source.push_str(&format!(
            "Subprog P{index}(ARG)\n  Local File TBLA [ALI]\n  Local Char SQLTEXT(200)\n  SQLTEXT = \"select a from TBLA where b = \" + ARG\n  Read [ALI]KEY1 = ARG\n  Gosub SHOW\n  Return\n  $SHOW\n  Execsql From \"5\" Sql SQLTEXT\n  Return\nEnd\n"
        ));
    }
    let start = std::time::Instant::now();
    let model = build(&source);
    let elapsed = start.elapsed();
    assert_eq!(model.sql_statements().len(), units);
    assert!(model.sql_statements().iter().all(|s| s.marked));
    assert_eq!(unknown_tables(&model), 0);
    assert!(
        elapsed < std::time::Duration::from_secs(10),
        "building took {elapsed:?}"
    );
}

#[test]
fn many_units_sharing_labels_and_appending_sql_build_in_linear_time() {
    let units = if cfg!(debug_assertions) {
        2_000
    } else {
        20_000
    };
    // Every unit jumps to one shared label that reads the unit's names, and to its own top-level label; the main body
    // appends to one SQL text and runs it after every append.
    let mut source = String::new();
    for index in 0..units {
        source.push_str(&format!(
            "SQLTEXT += \" and c{index} = 1\"\nExecsql From \"5\" Sql SQLTEXT\n"
        ));
    }
    source.push_str("End\n");
    for index in 0..units {
        source.push_str(&format!(
            "Subprog P{index}(ARG)\n  Local File TBLA [ALI]\n  Gosub SHOW\n  Gosub OWN{index}\nEnd\n$OWN{index}\n  Read [ALI]KEY1 = ARG\n  Return\n"
        ));
    }
    source.push_str("$SHOW\n  Read [ALI]KEY1 = ARG\n  Gosub OWN0\n  Return\n");
    let start = std::time::Instant::now();
    let model = build(&source);
    let elapsed = start.elapsed();
    assert_eq!(unknown_tables(&model), 0);
    let parameters: Vec<&Binding> = model
        .bindings()
        .iter()
        .filter(|b| b.name == "ARG")
        .collect();
    assert_eq!(parameters.len(), units);
    assert!(parameters.iter().all(|b| !model.is_unread(b)));
    assert!(
        model
            .sql_statements()
            .iter()
            .all(|s| s.text.len() < crate::assembly::MAX_ASSEMBLED_LEN + 100)
    );
    assert!(
        elapsed < std::time::Duration::from_secs(10),
        "building took {elapsed:?}"
    );
}

#[test]
fn a_top_level_label_assembles_on_the_main_body_text() {
    let source = "\
Local Char SQLTEXT(200)
SQLTEXT = \"select a from TBLX\"
Gosub RUN
End
$RUN
  SQLTEXT += \" where b = 1\"
  Execsql From \"5\" Sql SQLTEXT
Return
$AFRESH
  SQLTEXT = \"delete from TBLY\"
  Execsql From \"5\" Sql SQLTEXT
Return
";
    let model = build(source);
    let texts: Vec<&str> = model
        .sql_statements()
        .iter()
        .map(|s| s.text.trim())
        .collect();
    assert_eq!(
        texts,
        vec!["select a from TBLX  where b = 1", "delete from TBLY"]
    );
}

#[test]
fn sql_offsets_map_back_to_the_source_literal() {
    let source = "Local Char SQLTEXT(200)\nSQLTEXT = \"select a from \"\"TBLX\"\" where b = 1\"\nExecsql From \"5\" Sql SQLTEXT\n";
    let model = build(source);
    let sql = &model.sql_statements()[0];
    assert_eq!(sql.text.trim(), "select a from \"TBLX\" where b = 1");
    let from_at = sql.text.find("TBLX").unwrap();
    let range = sql.source_range(from_at..from_at + 4).unwrap();
    assert_eq!(text_of(source, range), "TBLX");
    let where_at = sql.text.find("where").unwrap();
    let range = sql.source_range(where_at..where_at + 5).unwrap();
    assert_eq!(text_of(source, range), "where");
}

#[test]
fn a_for_cursor_is_a_sql_statement() {
    let source = "Local Char NAMEV(20)\nFor (Char COLA) From \"5\" Sql \"select a from TBLX\" As [RES]\n  NAMEV = [RES]COLA\nNext\n";
    let model = build(source);
    assert_eq!(model.sql_statements().len(), 1);
    assert_eq!(model.sql_statements()[0].facts.read_tables, vec!["TBLX"]);
    let result = model.aliases().iter().find(|a| a.name == "RES").unwrap();
    assert_eq!(result.kind, crate::events::AliasKind::Result);
    assert!(result.resolved.is_none());
}

#[test]
fn a_table_that_is_a_variable_piece_is_unresolved() {
    let source = "Local Char SQLTEXT(200)\nLocal Char WTAB(20)\nSQLTEXT = \"select a from \" + WTAB\nExecsql From \"5\" Sql SQLTEXT\n";
    let model = build(source);
    let sql = &model.sql_statements()[0];
    assert!(sql.facts.unresolved);
    assert!(sql.facts.read_tables.is_empty());
}

// ---------------------------------------------------------------------------------------------------------------------
// Taint
// ---------------------------------------------------------------------------------------------------------------------

#[test]
fn input_reaches_sql_text_through_assignments() {
    let source = "\
Subprog SEARCH(TERM, LIMITV)
  Value Char TERM
  Value Integer LIMITV
  Local Char SQLTEXT(200)
  Local Char COPY1(50)
  COPY1 = TERM
  SQLTEXT = \"select a from TBLX where b = '\" + COPY1 + \"' and c < \" + LIMITV
  Execsql From \"5\" Sql SQLTEXT
End
";
    let model = build(source);
    let taint = model.taint();
    assert!(taint.is_marked("term"));
    assert!(taint.is_marked_text("TERM"));
    assert!(taint.is_marked_text("COPY1"));
    assert!(taint.is_marked_text("CoPy1"));
    // An Integer input cannot carry a quote: it taints, but not as text.
    assert!(taint.is_marked("LIMITV"));
    assert!(!taint.is_marked_text("LIMITV"));
    assert!(model.sql_statements()[0].marked);
}

#[test]
fn a_numeric_input_alone_does_not_taint_sql_text() {
    let source = "\
Subprog SEARCH(LIMITV)
  Value Integer LIMITV
  Local Char SQLTEXT(200)
  SQLTEXT = \"select a from TBLX where c < \" + LIMITV
  Execsql From \"5\" Sql SQLTEXT
End
";
    let model = build(source);
    assert!(!model.sql_statements()[0].marked);
}

#[test]
fn credentials_spread_through_assignments() {
    let source = "\
Local File TBLA [ABC]
Funprog LOGIN(USERV)
  Value Char USERV
  Local Char MYPWD(20)
  Local Char SHOWN(40)
  MYPWD = [ABC]PWDFIELD
  SHOWN = \"x\" + MYPWD
  Call LOGLINE(SHOWN, 0) From OTHER
  [ABC]NOTE = MYPWD
End SHOWN
";
    let model = build(source);
    assert!(model.taint().is_secret("MYPWD"));
    assert!(model.taint().is_secret("SHOWN"));
}

#[test]
fn taint_reaches_a_fixed_point_through_a_chain() {
    let source = "\
Subprog CHAIN(START1)
  Value Char START1
  Local Char A1(10), B1(10), C1(10), D1(10), E1(10), F1(10)
  F1 = E1
  E1 = D1
  D1 = C1
  C1 = B1
  B1 = A1
  A1 = START1
End
";
    let model = build(source);
    // The assignments are written against the flow of data; a fixed number of passes would stop early.
    assert!(model.taint().is_marked("F1"));
}

#[test]
fn labels_in_a_program_unit_are_units_that_share_its_scope() {
    let with_label = "Subprog WORK\n  Local Integer N\n  Gosub $INNER\n  Return\n  $INNER\n  N = 1\n  Local Integer M\n  Return\nEnd\nSubprog OTHER\n  M = 2\nEnd\n";
    let model = build(with_label);
    let kinds: Vec<(L4gUnitKind, Option<&str>)> = model
        .units()
        .iter()
        .map(|u| (u.kind, u.name.as_deref()))
        .collect();
    assert_eq!(
        kinds,
        vec![
            (L4gUnitKind::Main, None),
            (L4gUnitKind::Subprog, Some("WORK")),
            (L4gUnitKind::Label, Some("INNER")),
            (L4gUnitKind::Subprog, Some("OTHER")),
        ]
    );
    assert_eq!(model.units()[2].parent, Some(1));
    // N resolves inside the label; M, declared in the label, belongs to WORK's scope and is invisible in OTHER.
    let unresolved: Vec<&str> = unresolved(&model).map(|r| r.name.as_str()).collect();
    assert_eq!(unresolved, vec!["M"]);
    assert_eq!(model.resolve_call(&model.calls()[0]), Some(UnitId(2)));
}

#[test]
fn a_name_read_by_a_shared_label_is_a_use_in_every_caller() {
    let source = "Subprog FIRST(P)\n  Value Char P\n  Gosub $SHOW\nEnd\nSubprog SECOND(P)\n  Value Char P\n  Gosub $SHOW\nEnd\n$SHOW\n  Local Char C\n  C = P\n  Return\n";
    let model = build(source);
    let parameters: Vec<_> = model.bindings().iter().filter(|b| b.name == "P").collect();
    assert_eq!(parameters.len(), 2);
    for parameter in parameters {
        assert_eq!(model.references_of(parameter).count(), 1, "{parameter:?}");
    }
}

#[test]
fn a_for_column_type_does_not_change_a_same_named_parameter() {
    let source = "\
Subprog FIRST(STAMP)
  Value Char STAMP
End
Subprog SECOND
  Local Char QUERY(100)
  For (Datetime STAMP) From \"5\" Sql QUERY
  Next
End
";
    let model = build(source);
    assert!(model.taint().is_marked_text("STAMP"));
}

#[test]
fn a_sql_statement_knows_its_kind() {
    use crate::events::ExecsqlKind;
    let source = "\
Subprog RUNIT
  Local Char QUERY(100)
  QUERY = \"select a from t\"
  Execsql From \"5\" Sql QUERY
  For (Char A) From \"5\" Sql QUERY
  Next
End
";
    let model = build(source);
    let kinds: Vec<ExecsqlKind> = model.sql_statements().iter().map(|s| s.kind).collect();
    assert_eq!(kinds, vec![ExecsqlKind::Execsql, ExecsqlKind::ForCursor]);
}

// ---------------------------------------------------------------------------------------------------------------------
// Scoping of aliases, labels, scope codes and redeclarations
// ---------------------------------------------------------------------------------------------------------------------

/// The tables behind the alias accesses with `access`, sorted, without duplicates.
fn alias_tables(model: &SemanticModel, access: L4gTableAccess) -> Vec<String> {
    let mut tables: Vec<String> = model
        .table_accesses()
        .iter()
        .filter(|a| a.access == access)
        .filter_map(|a| a.table.as_ref())
        .flat_map(|t| t.tables.iter().cloned())
        .collect();
    tables.sort();
    tables.dedup();
    tables
}

/// The number of alias accesses whose table is unknown.
fn unknown_tables(model: &SemanticModel) -> usize {
    model
        .table_accesses()
        .iter()
        .filter(|a| a.table.is_none())
        .count()
}

#[test]
fn an_alias_reused_in_two_subprogs_keeps_each_table() {
    let source = "\
Subprog FIRST
  Local File TBLA [ALI]
  Read [ALI]KEY1 = 1
End
Subprog SECOND
  Local File TBLB [ALI]
  Read [ALI]KEY1 = 1
  Rewrite [ALI]
End
";
    let model = build(source);
    assert_eq!(
        alias_tables(&model, L4gTableAccess::Read),
        vec!["TBLA", "TBLB"]
    );
    assert_eq!(alias_tables(&model, L4gTableAccess::Write), vec!["TBLB"]);
}

#[test]
fn an_alias_redeclared_in_one_unit_reads_the_nearest_earlier_table() {
    let source = "\
Local File TBLA [ALI]
Read [ALI]KEY1 = 1
Local File TBLB [ALI]
Write [ALI]
";
    let model = build(source);
    assert_eq!(alias_tables(&model, L4gTableAccess::Read), vec!["TBLA"]);
    assert_eq!(alias_tables(&model, L4gTableAccess::Write), vec!["TBLB"]);
}

#[test]
fn an_alias_declared_in_one_subprog_is_unknown_in_another() {
    let source = "\
Subprog FIRST
  Local File TBLA [ALI]
End
Subprog SECOND
  Read [ALI]KEY1 = 1
End
";
    let model = build(source);
    assert!(alias_tables(&model, L4gTableAccess::Read).is_empty());
    assert_eq!(unknown_tables(&model), 1);
}

#[test]
fn the_same_label_in_two_subprogs_resolves_inside_the_caller() {
    let source = "\
Subprog FIRST
  Gosub $LOOP
  Return
  $LOOP
  Return
End
Subprog SECOND
  Gosub $LOOP
  Return
  $LOOP
  Return
End
";
    let model = build(source);
    let targets: Vec<Option<UnitId>> = model
        .calls()
        .iter()
        .map(|c| model.resolve_call(c))
        .collect();
    let labels: Vec<UnitId> = unit_ids(&model)
        .filter(|u| model.units()[u.0].kind == L4gUnitKind::Label)
        .collect();
    assert_eq!(labels.len(), 2);
    assert_eq!(targets, vec![Some(labels[0]), Some(labels[1])]);
}

#[test]
fn a_label_in_another_subprog_is_not_a_jump_target() {
    let source = "\
Subprog FIRST
  Gosub $ONLYSECOND
End
Subprog SECOND
  Return
  $ONLYSECOND
  Return
End
";
    let model = build(source);
    assert_eq!(model.unresolved_calls().count(), 1);
    assert_eq!(model.resolve_call(&model.calls()[0]), None);
}

#[test]
fn a_top_level_label_is_a_jump_target_from_every_unit() {
    let source = "\
Subprog FIRST
  Gosub $SHARED
End
Subprog SECOND
  Gosub $SHARED
End
$SHARED
Return
";
    let model = build(source);
    assert_eq!(model.unresolved_calls().count(), 0);
}

#[test]
fn a_scope_code_picks_the_class_of_the_binding() {
    let source = "\
Subprog FIRST
  Global Integer SHARED
End
Subprog SECOND
  Local Integer FSTAT, CURRIND
  [S]FSTAT = 1
  [G]CURRIND = 1
  [S]ADXMTO = 1
  [F]FLDQ = 1
  [L]SHARED = 2
  [V]SHARED = 3
End
";
    let model = build(source);
    let find = |code: char, name: &str| {
        model
            .references()
            .iter()
            .find(|r| r.scope_code == Some(code) && r.name == name)
            .unwrap_or_else(|| panic!("no [{code}]{name}"))
    };
    // `[S]`, `[G]` and `[F]` name system, table-metadata and field classes: never a local, never unresolved.
    for (code, name) in [
        ('S', "FSTAT"),
        ('G', "CURRIND"),
        ('S', "ADXMTO"),
        ('F', "FLDQ"),
    ] {
        let reference = find(code, name);
        assert_eq!(reference.binding, None, "[{code}]{name}");
        assert!(!reference.is_unresolved(), "[{code}]{name}");
    }
    // `[L]` never reaches a global declared in another unit; `[V]` does.
    assert_eq!(find('L', "SHARED").binding, None);
    assert!(find('L', "SHARED").is_unresolved());
    let global = find('V', "SHARED")
        .binding
        .expect("[V] binds to the global");
    assert_eq!(model.bindings()[global.0].kind, L4gDeclKind::Global);
}

#[test]
fn a_parameter_read_in_a_label_survives_a_redeclaring_label() {
    // The generated test-harness shape: a label redeclares the parameter names with `Local`.
    let source = "\
Subprog WORK(CODE, OTHER)
  Value Char CODE
  Value Char OTHER
  Gosub $RUN
End
$RUN
  Local Char RESULT
  RESULT = CODE + OTHER
Return
$TEST
  Local Char CODE(20)
  Local Char OTHER(20)
  CODE = \"a\"
  OTHER = \"b\"
Return
";
    let model = build(source);
    let work = unit_named(&model, "WORK");
    for binding in bindings_in(&model, work) {
        assert!(
            model.references_of(binding).next().is_some(),
            "{} is read in $RUN",
            binding.name
        );
    }
    // The harness label's own writes bind to its own locals.
    let test = unit_named(&model, "TEST");
    for binding in bindings_in(&model, test) {
        assert!(!binding.references.is_empty(), "{}", binding.name);
    }
}

#[test]
fn a_call_to_a_function_program_does_not_resolve() {
    let source = "Call HELPER\nEnd\nFunprog HELPER\nEnd 1\n";
    let model = build(source);
    assert_eq!(model.resolve_call(&model.calls()[0]), None);
}

#[test]
fn a_duplicate_declaration_in_one_unit_adds_no_second_binding() {
    let model = build("Subprog WORK(P)\n  Value Char P\n  Local Char P\n  P = \"a\"\nEnd\n");
    let work = unit_named(&model, "WORK");
    assert_eq!(bindings_in(&model, work).count(), 1);
}

#[test]
fn a_read_before_the_declaration_in_the_same_unit_is_flagged() {
    let source = "\
Subprog WORK
  N = 1
  Local Integer N
  Gosub $LATE
  Return
  $LATE
  M = 1
  Return
  Local Integer M
End
";
    let model = build(source);
    let early = model.references().iter().find(|r| r.name == "N").unwrap();
    let late = model.references().iter().find(|r| r.name == "M").unwrap();
    // Both resolve: a reference before its declaration in the same unit, and one in the label body, another unit, that
    // reads a name its owner declares later.
    assert!(early.binding.is_some());
    assert!(late.binding.is_some());
}

#[test]
fn a_label_name_may_repeat_under_different_owners_but_not_under_one() {
    let source = "\
Subprog FIRST
  Return
  $SAME
  Return
End
Subprog SECOND
  Return
  $SAME
  Return
  $SAME
  Return
End
$TOP
Return
$TOP
Return
";
    let model = build(source);
    // Only the first label of a name under one owner is a jump target.
    let first = unit_named(&model, "FIRST");
    let second = unit_named(&model, "SECOND");
    let from_first = model.label_from(first, "$same").unwrap();
    let from_second = model.label_from(second, "SAME").unwrap();
    assert_eq!(from_first.parent, Some(first));
    assert_eq!(from_second.parent, Some(second));
    let first_same = model
        .labels()
        .iter()
        .find(|l| l.name == "SAME" && l.parent == Some(second))
        .unwrap();
    assert_eq!(from_second.range, first_same.range);
    let top = model.label_from(first, "TOP").unwrap();
    assert_eq!(
        top.range,
        model
            .labels()
            .iter()
            .find(|l| l.name == "TOP")
            .unwrap()
            .range
    );
}

#[test]
fn a_call_reaches_a_subprog_and_not_a_function() {
    let source = "Call HELPER\nCall WORKER\nEnd\nFunprog HELPER\nEnd 1\nSubprog WORKER\nEnd\n";
    let model = build(source);
    assert_eq!(model.resolve_call(&model.calls()[0]), None);
    assert_eq!(model.unresolved_calls().count(), 1);
    assert_eq!(
        model.resolve_call(&model.calls()[1]),
        Some(unit_named(&model, "WORKER"))
    );
}

#[test]
fn program_unit_kinds_keep_their_own_parameters() {
    let source = "\
Funprog ONE(P)
  Value Char P
  Local Char T
  T = P
End T
Method TWO(Q)
  Value Char Q
  Local Char U
  U = Q
End
";
    let model = build(source);
    assert_eq!(unresolved(&model).count(), 0);
    for name in ["ONE", "TWO"] {
        let unit = unit_named(&model, name);
        assert!(model.units()[unit.0].kind.is_program());
        for binding in bindings_in(&model, unit) {
            assert_eq!(binding.scope, BindingScope::Unit, "{name} {}", binding.name);
            assert!(!binding.references.is_empty(), "{name} {}", binding.name);
        }
    }
}

#[test]
fn a_main_body_name_is_still_visible_in_a_called_subprog() {
    // Lenient on purpose: the binding is a `Script` name so a rule can tighten it later.
    let source = "Local Integer M\nCall WORK\nEnd\nSubprog WORK\n  M = 1\nEnd\n";
    let model = build(source);
    assert_eq!(unresolved(&model).count(), 0);
    let m = model.bindings().iter().find(|b| b.name == "M").unwrap();
    assert_eq!(m.scope, BindingScope::Script);
    assert_eq!(m.references.len(), 1);
}

#[test]
fn a_mask_field_use_is_recorded() {
    let source = "Local File TBLA [ABC]\nLocal Integer N\nN = [M:SCRN]FIELD1\n[M:SCRN]FIELD2 = N\nLocal Integer K\nK = [ABC]\n";
    let model = build(source);
    let masks: Vec<(String, String)> = model
        .events()
        .iter()
        .filter_map(|e| match e {
            SemanticEvent::FieldUse(f) => match &f.owner {
                crate::events::FieldOwner::Mask(mask) => Some((mask.clone(), f.field.clone())),
                crate::events::FieldOwner::Alias(_) => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(
        masks,
        vec![
            ("SCRN".to_string(), "FIELD1".to_string()),
            ("SCRN".to_string(), "FIELD2".to_string())
        ]
    );
}

#[test]
fn names_are_matched_in_any_case() {
    let source = "Local Integer Total\nTOTAL = total + 1\nGosub $show\nEnd\n$SHOW\nReturn\n";
    let model = build(source);
    assert_eq!(unresolved(&model).count(), 0);
    assert_eq!(model.unresolved_calls().count(), 0);
    let total = model.bindings().iter().find(|b| b.name == "TOTAL").unwrap();
    assert_eq!(total.references.len(), 2);
}

#[test]
fn a_default_file_line_does_not_shadow_the_declaration() {
    let source = "\
$SETUP
  Local File TBLA [ABC]
  Default File [ABC]
Return
$USE
  Read [ABC]KEY1 = 1
Return
";
    let model = build(source);
    assert_eq!(alias_tables(&model, L4gTableAccess::Read), vec!["TBLA"]);
}

#[test]
fn a_handler_label_outside_a_subprog_may_jump_back_into_it() {
    let source = "\
Subprog WORK
  Onerrgo $FAIL
  Local Integer N
  N = 1
  $DONE
  Onerrgo
End
$FAIL
  Goto DONE
Resume
";
    let model = build(source);
    assert_eq!(model.unresolved_calls().count(), 0);
    let jump = model
        .calls()
        .iter()
        .find(|c| c.callee.name == "DONE")
        .unwrap();
    assert_eq!(
        model.units()[model.resolve_call(jump).unwrap().0].parent,
        Some(1)
    );
}

#[test]
fn a_declaration_with_no_scope_word_declares_a_local() {
    let model = build("Integer COUNT\nChar NAME(20)\nCOUNT = 1\nNAME = \"a\"\n");
    assert_eq!(unresolved(&model).count(), 0);
    let bindings: Vec<(&str, L4gDeclKind, Option<&str>)> = model
        .bindings()
        .iter()
        .map(|b| (b.name.as_str(), b.kind, b.ty.as_deref()))
        .collect();
    assert_eq!(
        bindings,
        vec![
            ("COUNT", L4gDeclKind::Local, Some("integer")),
            ("NAME", L4gDeclKind::Local, Some("char"))
        ]
    );
}

#[test]
fn an_end_right_after_a_label_closes_it_and_one_after_a_return_does_not() {
    use biome_l4g_syntax::L4gSyntaxKind::{L4G_END_STATEMENT, L4G_RETURN_STATEMENT};
    let model = build("Gosub $FIRST\n$FIRST\nN = 1\nEnd\n$SECOND\nReturn\nEnd\n");
    let last_kind = |unit: UnitId| {
        model.units()[unit.0]
            .statements
            .iter()
            .rfind(|s| s.as_l4g_statement_separator().is_none())
            .map(|s| s.syntax().kind())
    };
    assert_eq!(
        last_kind(unit_named(&model, "FIRST")),
        Some(L4G_END_STATEMENT)
    );
    assert_eq!(
        last_kind(unit_named(&model, "SECOND")),
        Some(L4G_RETURN_STATEMENT)
    );
    assert_eq!(last_kind(UnitId(0)), Some(L4G_END_STATEMENT));
}

#[test]
fn handler_event_and_class_names_are_not_variables() {
    let source = "\
Local Integer ZC
Local Instance OBJ Using C_CLASS
Onevent EVENT_ONE Call HANDLER(ZC) From SCRIPT
Onevent EVENT_TWO Gosub $SHOW
OBJ = NewInstance C_CLASS AllocGroup OBJ
End
$SHOW
Return
";
    let model = build(source);
    assert_eq!(unresolved(&model).count(), 0);
    let names: Vec<&str> = model.references().iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, vec!["ZC", "OBJ", "OBJ"]);
}

#[test]
fn the_arguments_after_with_are_call_arguments() {
    let source = "Local Char MYPWD(20)\nCall LOGLINE With MYPWD From OTHER\nGoto DONE From OTHER\n";
    let model = build(source);
    assert_eq!(model.calls()[0].names, vec!["MYPWD"]);
    // A jump to another script is not local.
    assert_eq!(model.unresolved_calls().count(), 0);
}

#[test]
fn a_label_no_program_unit_reaches_runs_in_the_caller_scope() {
    let source = "\
Subprog SAMPLE
Local Integer KEEP
KEEP = 2
Gosub SHOW
End

$SHOW
KEEP = 3
Return

$OUVRE
Local Integer KEEP
Return

$LATER
KEEP = 1
Return
";
    let model = build(source);
    assert!(model.runs_in_caller_scope(UnitId(0)), "the main body");
    assert!(!model.runs_in_caller_scope(unit_named(&model, "SAMPLE")));
    assert!(!model.runs_in_caller_scope(unit_named(&model, "SHOW")));
    assert!(model.runs_in_caller_scope(unit_named(&model, "OUVRE")));
    assert!(model.runs_in_caller_scope(unit_named(&model, "LATER")));
    // `$LATER` is not attached to the program unit before it: its `KEEP` is the one `$OUVRE` declares.
    let later = unit_named(&model, "LATER");
    let read = model
        .references()
        .iter()
        .find(|r| r.unit == later)
        .expect("a reference in $LATER");
    let binding = &model.bindings()[read.binding.expect("resolved").0];
    assert_eq!(binding.unit, unit_named(&model, "OUVRE"));
}

#[test]
fn an_action_label_that_shares_a_helper_with_a_program_unit_stays_in_the_caller_scope() {
    let model = build(
        "\
$ACTION
Gosub HELPER
Return

Subprog SAMPLE
Gosub HELPER
End

$HELPER
Return
",
    );
    assert!(model.runs_in_caller_scope(unit_named(&model, "ACTION")));
    assert!(!model.runs_in_caller_scope(unit_named(&model, "HELPER")));
}
