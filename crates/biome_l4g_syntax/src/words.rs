//! The Sage X3 4GL word table: statement verbs that the grammar does not type, and built-in functions. The formatter
//! and the parser read it. Keywords of the grammar are not here: the kinds source (`l4g_kinds_src.rs`) is the only
//! keyword list, and the lexer finds them with `L4gSyntaxKind::from_keyword`.
//!
//! Every entry is checked against Sage's public 4GL documentation: the keywords glossary
//! (<https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/x3script-keywords-glossary.md>)
//! or an instruction page (<https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/instructions/>).
//! See `THIRD_PARTY_NOTICES.md`. The glossary words that the grammar does not type (including the Deprecated and
//! Internal ones, which Sage says remain reserved) are listed here; system variables are plain names and have no
//! entry.
//!
//! Roles: `VERB` starts a statement that parses as a command; `FUNC` is a built-in function. A word may have both
//! (`closelog`). A keyword that is also a function (`mod`, `not`, `xor`, `func`, `fmet`) keeps its `FUNC` role.
//!
//! The table is sorted by text, in lower case, so a lookup is a binary search; a test checks the order.

use biome_string_case::StrLikeExtension;

/// The word starts a statement that the grammar does not type: it parses as a command.
const VERB: u8 = 1;
/// The word is a built-in function.
const FUNC: u8 = 2;

/// One word of the language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Word {
    /// The lower-case text.
    text: &'static str,
    /// A bit set of `VERB` and `FUNC`.
    roles: u8,
}

const fn w(text: &'static str, roles: u8) -> Word {
    Word { text, roles }
}

/// Every word, sorted by text.
#[rustfmt::skip]
const WORDS: &[Word] = &[
    w("abs", FUNC),
    w("ach", FUNC),
    w("acos", FUNC),
    w("actzo", VERB),
    w("additm", VERB),
    w("addmen", VERB),
    w("addmonth", FUNC),
    w("adxmac", FUNC),
    w("adxpno", FUNC),
    w("adxseek", FUNC),
    w("adxtcp", FUNC),
    w("adxuid", FUNC),
    w("affzo", VERB),
    w("allocgrp", FUNC),
    w("anasql", VERB),
    w("anp", FUNC),
    w("append", VERB),
    w("ar2", FUNC),
    w("arr", FUNC),
    w("ascii", FUNC),
    w("ash", FUNC),
    w("asin", FUNC),
    w("askui", VERB),
    w("assign", VERB),
    w("atan", FUNC),
    w("atan2", FUNC),
    w("ath", FUNC),
    w("avg", FUNC),
    w("aweek", FUNC),
    w("b64decode", FUNC),
    w("b64encode", FUNC),
    w("blk", VERB),
    w("boxact", VERB),
    w("boxinp", VERB),
    w("break", VERB),
    w("callilog", VERB),
    w("calliu", VERB),
    w("callmet", VERB),
    w("callocx", VERB),
    w("callui", VERB),
    w("cast", FUNC),
    w("ch", FUNC),
    w("checkpath", FUNC),
    w("chgfmt", VERB),
    w("chgstl", VERB),
    w("chgtbk", VERB),
    w("chgtfd", VERB),
    w("chgtzn", VERB),
    w("chr$", FUNC),
    w("clacmp", FUNC),
    w("clalev", FUNC),
    w("clanam", FUNC),
    w("clanbs", FUNC),
    w("clasiz", FUNC),
    w("clavar", FUNC),
    w("clldap", VERB),
    w("close", VERB),
    w("closelog", VERB | FUNC),
    w("cnp", FUNC),
    w("columns", VERB),
    w("contains$", VERB),
    w("copfile", VERB),
    w("cos", FUNC),
    w("ctrans", FUNC),
    w("curr", VERB),
    w("date$", FUNC),
    w("datetime$", FUNC),
    w("day", FUNC),
    w("day$", FUNC),
    w("dayn", FUNC),
    w("dbgaff", VERB),
    w("dela", VERB),
    w("deletebykey", VERB),
    w("delfile", VERB | FUNC),
    w("dim", FUNC),
    w("dir$", FUNC),
    w("disable", VERB),
    w("discombo", VERB),
    w("dislbox", VERB),
    w("diszo", VERB),
    w("edi", VERB),
    w("effzo", VERB),
    w("enable", VERB),
    w("envzo", VERB),
    w("eomonth", FUNC),
    w("errbox", VERB),
    w("errl", FUNC),
    w("errm", FUNC),
    w("errmes$", FUNC),
    w("errn", FUNC),
    w("errp", FUNC),
    w("escjson", FUNC),
    w("evalue", VERB | FUNC),
    w("evaluesdata", FUNC),
    w("exp", FUNC),
    w("extended", VERB),
    w("fac", FUNC),
    w("field", VERB | FUNC),
    w("filexist", FUNC),
    w("filinfo", FUNC),
    w("fillbox", VERB),
    w("filpath", FUNC),
    w("find", FUNC),
    w("fix", FUNC),
    w("flush", VERB),
    w("fmet", FUNC),
    w("format$", FUNC),
    w("formula", VERB | FUNC),
    w("freegroup", VERB),
    w("freeheap", FUNC),
    w("freeinstance", VERB),
    w("freemem", FUNC),
    w("freesnapshot", VERB | FUNC),
    w("fstat", FUNC),
    w("func", FUNC),
    w("gdat$", FUNC),
    w("gdatetime$", FUNC),
    w("getbit", FUNC),
    w("getenv$", FUNC),
    w("getlogname", FUNC),
    w("getmodified", FUNC),
    w("getseq", VERB),
    w("getui", VERB),
    w("getuuid", FUNC),
    w("grizo", VERB),
    w("heapdmp", FUNC),
    w("hint", VERB),
    w("infbox", VERB),
    w("infimg", VERB),
    w("inftxt", VERB),
    w("inpbox", VERB),
    w("insa", VERB),
    w("instr", FUNC),
    w("int", FUNC),
    w("inter", VERB),
    w("iomode", VERB),
    w("key", VERB),
    w("kill", VERB),
    w("left$", FUNC),
    w("leftbox", VERB),
    w("len", FUNC),
    w("listimp", VERB),
    w("ln", FUNC),
    w("lobsize", FUNC),
    w("log", FUNC),
    w("logicclose", VERB),
    w("max", FUNC),
    w("maxtab", FUNC),
    w("men", VERB),
    w("mesbox", VERB),
    w("mess", FUNC),
    w("mid$", FUNC),
    w("min", FUNC),
    w("mod", FUNC),
    w("modified", FUNC),
    w("month", FUNC),
    w("month$", FUNC),
    w("movfile", VERB),
    w("nap", VERB),
    w("nbrecord", FUNC),
    w("nday", FUNC),
    w("nday$", FUNC),
    w("newinstance", VERB | FUNC),
    w("nohint", VERB),
    w("nointer", VERB),
    w("not", FUNC),
    w("null", FUNC),
    w("nulluuid", FUNC),
    w("num$", FUNC),
    w("nxldap", VERB),
    w("objectexist", FUNC),
    w("objectnbs", FUNC),
    w("objecttype", FUNC),
    w("objectvar", FUNC),
    w("onevent", VERB),
    w("onkey", VERB),
    w("opadxd", VERB),
    w("openi", VERB),
    w("openio", VERB),
    w("openlog", VERB | FUNC),
    w("openo", VERB),
    w("opldap", VERB),
    w("opsock", VERB),
    w("parse", FUNC),
    w("parseinstance", VERB),
    w("pat", FUNC),
    w("pi", FUNC),
    w("pick", VERB),
    w("pikltb", VERB),
    w("pmt", VERB),
    w("pokltb", VERB),
    w("prd", FUNC),
    w("prev", VERB),
    w("putseq", VERB),
    w("qstbox", VERB),
    w("raz", VERB),
    w("rdseq", VERB),
    w("reb", VERB),
    w("renamefile", VERB | FUNC),
    w("report", VERB),
    w("resume", VERB),
    w("reverttosnapshot", FUNC),
    w("revertupdtick", FUNC),
    w("rewritebykey", VERB),
    w("right$", FUNC),
    w("rnd", FUNC),
    w("rowcount", FUNC),
    w("run", VERB),
    w("saizo", VERB),
    w("seek", VERB),
    w("seg$", FUNC),
    w("selbox", VERB),
    w("seldest", VERB),
    w("select$", VERB),
    w("selimp", VERB),
    w("send", VERB),
    w("setbit", FUNC),
    w("setfct", VERB),
    w("setinstance", VERB),
    w("setinstancenosys", VERB),
    w("setlbox", VERB),
    w("setlob", VERB),
    w("setmdu", VERB),
    w("setmode", VERB),
    w("setmok", VERB),
    w("sgn", FUNC),
    w("sh", FUNC),
    w("sigma", FUNC),
    w("sin", FUNC),
    w("sleep", VERB),
    w("sorta", VERB),
    w("space$", FUNC),
    w("sqr", FUNC),
    w("srldapbs", VERB),
    w("srldaplv", VERB),
    w("srldaptr", VERB),
    w("stability", VERB),
    w("strdecode", FUNC),
    w("strencode", FUNC),
    w("string$", FUNC),
    w("sum", FUNC),
    w("system", VERB),
    w("tan", FUNC),
    w("th", FUNC),
    w("time", FUNC),
    w("time$", FUNC),
    w("timestamp$", FUNC),
    w("titcol", VERB),
    w("tolower", FUNC),
    w("tosdata", FUNC),
    w("toupper", FUNC),
    w("touuid", FUNC),
    w("transmask", VERB),
    w("trtcou", FUNC),
    w("type", FUNC),
    w("unescjson", FUNC),
    w("uni", FUNC),
    w("uniqid", FUNC),
    w("uuid$", FUNC),
    w("val", FUNC),
    w("var", FUNC),
    w("ver$", FUNC),
    w("vireblc", FUNC),
    w("week", FUNC),
    w("writeb", VERB),
    w("wrseq", VERB),
    w("xgetchar", FUNC),
    w("xor", FUNC),
    w("year", FUNC),
];

/// The word's entry, ignoring ASCII case.
fn lookup(text: &str) -> Option<&'static Word> {
    let lower = text.to_ascii_lowercase_cow();
    WORDS
        .binary_search_by(|word| word.text.cmp(lower.as_ref()))
        .ok()
        .map(|index| &WORDS[index])
}

fn has_role(text: &str, role: u8) -> bool {
    lookup(text).is_some_and(|word| word.roles & role != 0)
}

/// Words that start a statement and are not typed by the grammar: they parse as a command.
pub fn is_command_verb(text: &str) -> bool {
    has_role(text, VERB)
}

/// Built-in functions. A name that ends with `$` is always a function.
pub fn is_builtin_function(text: &str) -> bool {
    text.ends_with('$') || has_role(text, FUNC)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sorted_lower_case_and_unique() {
        for pair in WORDS.windows(2) {
            assert!(
                pair[0].text < pair[1].text,
                "{} / {}",
                pair[0].text,
                pair[1].text
            );
        }
        for word in WORDS {
            assert!(
                word.text.bytes().all(|b| !b.is_ascii_uppercase()),
                "{}",
                word.text
            );
            assert_ne!(word.roles, 0, "{}", word.text);
        }
    }

    #[test]
    fn reference_listed_words_are_in_the_table() {
        // The Public and New instructions that the grammar does not type.
        for word in [
            "append",
            "deletebykey",
            "freegroup",
            "freeinstance",
            "newinstance",
            "renamefile",
            "rewritebykey",
            "setinstance",
            "writeb",
            "contains$",
            "select$",
            "parseinstance",
        ] {
            assert!(lookup(word).is_some(), "{word}");
        }
    }

    #[test]
    fn lookups_ignore_case_and_never_match_long_words() {
        assert!(is_command_verb("OpenO") && is_command_verb("BREAK"));
        assert!(is_builtin_function("LEN") && is_builtin_function("Left$"));
        assert!(!is_command_verb("aVeryLongWordThatIsNotAnyVerbAtAll"));
        assert!(!is_command_verb("affzo-"));
    }

    #[test]
    fn the_classic_instructions_are_verbs() {
        // Deprecated Classic instructions that real version 6 and 7 code still uses.
        for word in [
            "boxact", "boxinp", "inpbox", "mesbox", "selbox", "setmode", "callmet",
        ] {
            assert!(
                is_command_verb(word) && !is_builtin_function(word),
                "{word}"
            );
        }
    }

    #[test]
    fn affzo_is_a_verb_only() {
        assert!(is_command_verb("Affzo") && !is_builtin_function("Affzo"));
    }
}
