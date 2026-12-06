//! Platform names held as data: globals the runtime defines, types that carry no text, and credential names.
//!
//! The lists hold names that standard scripts use. No name comes from a customer script.

/// Variables the platform defines in every script, so a reference to one is not "unresolved".
///
/// The system variables of the keyword glossary ("System variables or methods", public, deprecated and internal), less
/// the methods (`this`, `snapshot`, the accessor switches), plus `adxmod`, `adxpgm` and the global context object
/// `gactx` (not in the glossary). Scripts write them without `[S]` (`mkstat = 2` in a field action). Lower case
/// and sorted; compare with [`is_known_global`].
/// <https://developer.sage.com/x3/docs/latest/guides/x3-development-platform/platform-reference/4gl/x3script-keywords-glossary.md>
const KNOWN_GLOBALS: &[&str] = &[
    "actihgup",
    "adxcpw",
    "adxctx",
    "adxcus",
    "adxdbc",
    "adxdbo",
    "adxdbx",
    "adxdcs",
    "adxdir",
    "adxdlrec",
    "adxdpg",
    "adxfmt",
    "adxfname",
    "adxftl",
    "adxgtb",
    "adxifs",
    "adxirs",
    "adxium",
    "adxkpg",
    "adxksp",
    "adxlig",
    "adxlog",
    "adxmbm",
    "adxmda",
    "adxmod",
    "adxmother",
    "adxmpgpro",
    "adxmpgtrt",
    "adxmpr",
    "adxmso",
    "adxmto",
    "adxmua",
    "adxmxl",
    "adxovf",
    "adxovs",
    "adxpgm",
    "adxrob",
    "adxsax",
    "adxsca",
    "adxses",
    "adxsqlrec",
    "adxtct",
    "adxtlk",
    "adxtms",
    "adxtrl",
    "adxtro",
    "adxtrp",
    "adxtuc",
    "adxtul",
    "adxtut",
    "adxuprec",
    "adxusr",
    "adxwrb",
    "ctxinfo",
    "currbox",
    "currind",
    "currlen",
    "datesyst",
    "dbgduration",
    "dbgexcept",
    "dbglineoffset",
    "dbglog",
    "dbglong",
    "dbgmode",
    "dbgstr",
    "dclkey",
    "extsize",
    "fileabre",
    "filename",
    "filenume",
    "fstat",
    "gactx",
    "indcum",
    "indice",
    "isomess",
    "keylen",
    "keyname",
    "keyuniq",
    "locfshost",
    "locfsqon",
    "locfsqport",
    "lockwait",
    "maxheap",
    "maxmem",
    "menchoix",
    "messname",
    "mkstat",
    "nbind",
    "nbzon",
    "nolign",
    "nolign1",
    "nomap",
    "password",
    "pcolor",
    "reckey",
    "sadmem",
    "secmod",
    "stat1",
    "status",
    "tairec",
    "titre",
    "updtick",
    "zc",
    "zoncou",
    "zonsor",
    "zonsui",
];

/// `true` when `name` (any case) is a platform-defined global.
pub(crate) fn is_known_global(name: &str) -> bool {
    KNOWN_GLOBALS
        .binary_search_by(|known| {
            known
                .bytes()
                .cmp(name.bytes().map(|b| b.to_ascii_lowercase()))
        })
        .is_ok()
}

/// Declared types that cannot carry a quote or an operator, so a value of that type does not taint text.
const NON_TEXT_TYPES: &[&str] = &[
    "date", "datetime", "integer", "shortint", "tinyint", "decimal", "double", "float", "boolean",
    "real", "long", "byte",
];

/// `true` for a declared type that cannot carry text.
pub(crate) fn is_non_text_type(ty: &str) -> bool {
    verb_in(NON_TEXT_TYPES, ty)
}

/// `true` when `name` looks like a credential.
///
/// The name is cut into its runs of letters (`W_PWD2` gives `W` and `PWD`). A run is a credential when it ends with
/// `PASS`, `PASSWORD`, `PASSWD` or `PWD` and is not an English word that ends with `PASS` (`COMPASS`, `BYPASS`), or when
/// it holds `TOKEN` or `SECRET`; so `MYPASS` and `USERPWD` are, `COMPASS` and `PASTE` are not.
pub fn is_secret_name(name: &str) -> bool {
    const WORDS_ENDING_IN_PASS: &[&str] = &[
        "COMPASS",
        "BYPASS",
        "SURPASS",
        "TRESPASS",
        "OVERPASS",
        "UNDERPASS",
    ];
    name.to_ascii_uppercase()
        .split(|c: char| !c.is_ascii_alphabetic())
        .any(|run| {
            (["PASS", "PASSWORD", "PASSWD", "PWD"]
                .iter()
                .any(|end| run.ends_with(end))
                && !WORDS_ENDING_IN_PASS.contains(&run))
                || run.contains("TOKEN")
                || run.contains("SECRET")
        })
}

/// Command verbs that write a record by key. They take the alias as their first argument.
pub(crate) const KEYED_WRITE_VERBS: &[&str] = &["deletebykey", "rewritebykey"];

/// `true` when `verb` (any case) is in `list`.
pub(crate) fn verb_in(list: &[&str], verb: &str) -> bool {
    list.iter().any(|v| v.eq_ignore_ascii_case(verb))
}

#[cfg(test)]
mod tests {
    use super::{KNOWN_GLOBALS, is_known_global, is_secret_name};

    #[test]
    fn the_known_globals_are_sorted_and_matched_in_any_case() {
        assert!(KNOWN_GLOBALS.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(is_known_global("MKSTAT") && is_known_global("fstat") && !is_known_global("MYVAR"));
    }

    #[test]
    fn a_secret_name_is_matched_by_its_letter_runs() {
        for name in [
            "PASS",
            "MYPASS",
            "PASSWD",
            "W_PASSWORD",
            "USERPWD",
            "APITOKEN",
            "SECRET2",
        ] {
            assert!(is_secret_name(name), "{name}");
        }
        for name in ["COMPASS", "PASTE", "PASSAGE", "BYPASS", "SPASM"] {
            assert!(!is_secret_name(name), "{name}");
        }
    }
}
