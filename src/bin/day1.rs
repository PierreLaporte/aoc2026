use std::{cmp::Reverse, collections::HashMap, fs};

fn main() {
    let content = fs::read_to_string("input/1.txt").unwrap();
    let lines: Vec<&str> = content.lines().collect();

    let mut counters: HashMap<i32, i64> = HashMap::new();
    for line in lines {
        let number: i32 = line.parse().unwrap();
        *counters.entry(number).or_insert(0) += 1;
    }

    let mut sorted: Vec<(i32, i64)> = counters.into_iter().collect();
    sorted.sort_by_key(|&(_, v)| Reverse(v));

    println!(
        "most seen values result : {}*{}*{} = {}",
        sorted[0].0,
        sorted[1].0,
        sorted[2].0,
        sorted[0].0 * sorted[1].0 * sorted[2].0
    );

    println!(
        "least seen values result : {}*{}*{} = {}",
        sorted[sorted.len() - 1].0,
        sorted[sorted.len() - 2].0,
        sorted[sorted.len() - 3].0,
        sorted[sorted.len() - 1].0 * sorted[sorted.len() - 2].0 * sorted[sorted.len() - 3].0
    );
}
