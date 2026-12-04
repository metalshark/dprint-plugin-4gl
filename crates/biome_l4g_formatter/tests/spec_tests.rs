mod spec_test;

mod formatter {
    mod l4g_module {
        tests_macros::gen_tests! {"tests/specs/l4g/**/*.src", crate::spec_test::run, ""}
    }
}
