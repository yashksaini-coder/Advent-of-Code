use std::cmp::Reverse;
use std::collections::HashMap;

/// Distinct IDs ordered from most to least common, ties broken by ID.
fn by_frequency(ids: &[u64]) -> Vec<u64> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for &id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
    ranked.sort_by_key(|&(id, count)| (Reverse(count), id));
    ranked.into_iter().map(|(id, _)| id).collect()
}

fn main() {
    let input = std::fs::read_to_string("inputs/01.txt").expect("missing inputs/01.txt");
    let ids: Vec<u64> = input
        .split_whitespace()
        .map(|s| s.parse().expect("ID should be a number"))
        .collect();

    let ranked = by_frequency(&ids);
    let most_common: u64 = ranked.iter().take(3).product();
    let least_common: u64 = ranked.iter().rev().take(3).product();

    println!("part 1: {most_common}");
    println!("part 2: {least_common}");
}
