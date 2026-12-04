//! A brute-force sweep shared by the parser property tests and, by path, the formatter ones.

/// Calls `check` on every text made of 0 to `max_len` elements of `alphabet`, each element followed by `separator`,
/// behind `prefix`. The work is split over the available cores; a panic in `check` fails the sweep. `check` names the
/// input in its own failure message.
pub fn sweep(
    alphabet: &[&str],
    max_len: u32,
    prefix: &str,
    separator: &str,
    check: impl Fn(&str) + Sync,
) {
    assert!(!alphabet.is_empty(), "the alphabet is empty");
    let threads = std::thread::available_parallelism().map_or(4, usize::from);
    let check = &check;
    for len in 0..=max_len {
        let count = alphabet.len().pow(len);
        std::thread::scope(|scope| {
            for thread in 0..threads {
                scope.spawn(move || {
                    for mut index in (thread..count).step_by(threads) {
                        let mut text = String::from(prefix);
                        for _ in 0..len {
                            text.push_str(alphabet[index % alphabet.len()]);
                            text.push_str(separator);
                            index /= alphabet.len();
                        }
                        check(&text);
                    }
                });
            }
        });
    }
}
