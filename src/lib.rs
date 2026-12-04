pub mod template;

// Use this file to add helper functions and additional modules.

pub fn count<T>(input: Vec<T>) -> std::collections::HashMap<T, u64> where T: Eq, T: std::hash::Hash {
    use std::collections::HashMap;

    let mut counts: HashMap<T, u64> = HashMap::new();

    for num in input {
        let count = counts.entry(num).or_insert(0);
        *count += 1;
    }

    counts
}
