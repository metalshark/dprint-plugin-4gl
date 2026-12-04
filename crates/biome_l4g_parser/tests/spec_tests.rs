mod invariants;
mod spec_test;

mod ok {
    //! Tests that are valid Sage X3 4GL
    tests_macros::gen_tests! {"tests/l4g_test_suite/ok/**/*.src", crate::spec_test::run, "ok"}
}

mod err {
    //! Tests that must fail because they are not valid Sage X3 4GL
    tests_macros::gen_tests! {"tests/l4g_test_suite/err/**/*.src", crate::spec_test::run, "error"}
}
