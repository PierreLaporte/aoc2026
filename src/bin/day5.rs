use std::{collections::HashSet, fs};

use regex::Regex;

fn main() {
    let content = fs::read_to_string("input/5.txt").unwrap();
    let buttons: Vec<&str> = content.split_whitespace().collect();

    let possible_instructions = parse_buttons(buttons);

    let depth = 3;
    let init = 0u64;
    let mut results_3_presses = HashSet::new();
    find_all_possible_values(init, &possible_instructions, depth, &mut results_3_presses);
    println!("3 presses sum = {}", results_3_presses.iter().sum::<u64>());
    let mut results_no_limit = HashSet::new();
    find_all_possible_values_no_depth(init, &possible_instructions, &mut results_no_limit);
    println!("no limit sum = {}", results_no_limit.iter().sum::<u64>())
}

#[derive(Debug)]
struct PossibleInstructions {
    bksp: bool,
    oct: bool,
    multiply: Vec<u64>,
    divide: Vec<u64>,
    switch: Vec<(char, char)>,
    digits: Vec<char>,
}

fn find_all_possible_values(
    v: u64,
    instructions: &PossibleInstructions,
    depth: u16,
    results: &mut HashSet<u64>,
) {
    if depth == 0 {
        return;
    }

    for next in apply_instructions(v, instructions) {
        results.insert(next);
        find_all_possible_values(next, instructions, depth - 1, results);
    }
}

// break condition : more than 4 digits
fn find_all_possible_values_no_depth(
    v: u64,
    instructions: &PossibleInstructions,
    results: &mut HashSet<u64>,
) {
    for next in apply_instructions(v, instructions) {
        if results.contains(&next) {
            continue;
        }
        if next <= 9999 {
            results.insert(next);
            find_all_possible_values_no_depth(next, instructions, results);
        }
    }
}

fn apply_instructions(v: u64, instructions: &PossibleInstructions) -> Vec<u64> {
    let mut results = Vec::new();
    if instructions.bksp {
        results.push(bksp(v));
    }
    if instructions.oct {
        results.push(oct(v));
    }
    for &div in &instructions.divide {
        results.push((v as f64 / div as f64) as u64);
    }
    for &mult in &instructions.multiply {
        results.push(v * mult);
    }
    for &(orig, new) in &instructions.switch {
        results.push(switch(v, orig, new));
    }
    for &d in &instructions.digits {
        results.push(digit(v, d));
    }
    results
}

fn bksp(n: u64) -> u64 {
    let s = n.to_string();
    if s.len() <= 1 {
        return 0;
    }
    s[..s.len() - 1].parse::<u64>().unwrap()
}

fn oct(mut n: u64) -> u64 {
    let mut result = 0;
    let mut pow = 1;
    while n > 0 {
        result += (n & 7) * pow;
        pow *= 10;
        n >>= 3;
    }
    result
}

fn switch(n: u64, orig: char, new: char) -> u64 {
    n.to_string()
        .replace(orig, &new.to_string())
        .parse()
        .unwrap()
}

fn digit(n: u64, digit: char) -> u64 {
    format!("{}{}", n, digit).parse().unwrap()
}

fn parse_buttons(buttons: &[&str]) -> PossibleInstructions {
    let mut possible_instructions = PossibleInstructions {
        bksp: buttons.contains(&"[bksp]"),
        oct: buttons.contains(&"[oct]"),
        multiply: Vec::new(),
        divide: Vec::new(),
        switch: Vec::new(),
        digits: Vec::new(),
    };

    let multiply_regex = Regex::new(r"\[\*(.*)\]").unwrap();
    let divide_regex = Regex::new(r"\[\/(.*)\]").unwrap();
    let switch_regex = Regex::new(r"\[(.*)->(.*)\]").unwrap();
    let digits_regex = Regex::new(r"\[([0-9])\]").unwrap();

    for button in buttons {
        if let Some(caps) = multiply_regex.captures(button) {
            possible_instructions
                .multiply
                .push(caps[1].parse().unwrap());
        } else if let Some(caps) = divide_regex.captures(button) {
            possible_instructions.divide.push(caps[1].parse().unwrap());
        } else if let Some(caps) = digits_regex.captures(button) {
            possible_instructions.digits.push(caps[1].parse().unwrap());
        } else if let Some(caps) = switch_regex.captures(button) {
            possible_instructions
                .switch
                .push((caps[1].parse().unwrap(), caps[2].parse().unwrap()));
        }
    }
    possible_instructions
}
