mod spec_test;

mod specs {
    //! One folder per rule, `tests/specs/<group>/<rule>/`: the rule alone runs on each fixture.
    tests_macros::gen_tests! {"tests/specs/**/*.src", crate::spec_test::run, "lint"}
}

mod suppression {
    //! Suppression comments, with the suppression actions shown under each diagnostic.
    tests_macros::gen_tests! {"tests/suppression/**/*.src", crate::spec_test::run, "suppression"}
}
