use std::fs;

use regex::Regex;

fn main() {
    let content = fs::read_to_string("input/5.txt").unwrap();
    let buttons: Vec<&str> = content.split_whitespace().collect();

    let possible_instructions = parse_buttons(buttons);

    let depth = 3;
    let init = 0u64;
    let result_3_presses =
        find_all_possible_values(init, &possible_instructions, depth).expect("should not get none");
    println!("3 presses sum = {}", result_3_presses.iter().sum::<u64>());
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
    mut depth: u16,
) -> Option<Vec<u64>> {
    if depth == 0 {
        return None;
    }
    depth -= 1;

    let mut results = apply_instructions(v, instructions);
    let mut all_sub_results = Vec::new();
    for &result in &results {
        match find_all_possible_values(result, instructions, depth) {
            Some(mut sub_results) => all_sub_results.append(&mut sub_results),
            None => break,
        }
    }
    results.append(&mut all_sub_results);
    Some(results)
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
    return *&s[..s.len() - 1].parse::<u64>().unwrap();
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
    format!("{}{}", n.to_string(), digit).parse().unwrap()
}

fn parse_buttons(buttons: Vec<&str>) -> PossibleInstructions {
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
