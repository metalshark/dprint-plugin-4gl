# Tests macros

A set of utilities that automatically generate unit tests from files.

## Usage

`gen_tests!` takes three arguments:

1. A glob passed to [globwalk](https://github.com/gilnaa/globwalk), relative to the crate's `Cargo.toml`. For the pattern format see the [gitignore pattern rules](https://git-scm.com/docs/gitignore#_pattern_format).
2. The function called with the paths of each file.
3. A string literal that is passed on to the function as its file type (this repository passes `"ok"`, `"error"` or an empty string).

The function takes four `&str` arguments: the full path of the input file, the full path of the matching `.expected` file, the directory of the input file relative to `tests`, and the file type. Put the macro inside a module to keep the generated tests together:

```rust
mod some_mod {
    tests_macros::gen_tests! {"tests/specs/**/*.src", run_test, "ok"}

    fn run_test(input_file: &str, expected_file: &str, test_directory: &str, file_type: &str) {
        println!("{input_file} {expected_file} {test_directory} {file_type}");
    }
}
```

The test name is the snake case version of the file name, and the folders below `tests` become nested modules. For each file the macro generates a test that calls the function, for example with `tests/specs/sometest.src` and `tests/specs/sometest.expected.src`. A file whose name contains `expected` is not an input.

The macro expands when the crate is compiled, so after you add or delete a fixture, touch the file that holds the macro call (for example `tests/spec_tests.rs`) before you run the tests again.
