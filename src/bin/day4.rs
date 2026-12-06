use std::fs;

fn main() {
    let content = fs::read_to_string("input/4.txt").unwrap();
    let lines: Vec<&str> = content.lines().collect();
    let mut result = 0;
    for line in &lines {
        println!("line = {line}");
        let smallest_instruction_count = find_smallest_instruction_count(line);
        result += smallest_instruction_count;
        println!("smallest instruction count : {smallest_instruction_count}");
    }
    println!("result = {result}");
}

fn find_smallest_instruction_count(line: &str) -> usize {
    let alphabet = ['r', 'o', 'y', 'g', 'b', 'v'];

    let u8_alphabet: Vec<u8> = alphabet
        .iter()
        .map(|&c| {
            assert!(c.is_ascii(), "caractère non ASCII : {c:?}");
            c as u8
        })
        .collect();

    if is_one_instruction(line) {
        return 1;
    }
    let trimmed_line = line.trim_end_matches("?");

    let u8_trimmed_line: Vec<u8> = trimmed_line
        .chars()
        .map(|c| {
            assert!(c.is_ascii(), "caractère non ASCII : {c:?}");
            c as u8
        })
        .collect();

    let mut smallest_instruction_count = line.len();
    par_for_each_fill(&u8_trimmed_line, &u8_alphabet, |i| {
        let smallest_period = smallest_period(i);
        if smallest_period < smallest_instruction_count {
            smallest_instruction_count = smallest_period;
        }
    });
    smallest_instruction_count
}

fn is_one_instruction(line: &str) -> bool {
    let mut first_char_found = '*';
    for char in line.chars() {
        if char == '?' {
            continue;
        } else {
            if first_char_found == '*' {
                first_char_found = char;
            } else if char != first_char_found {
                return false;
            }
        }
    }
    return true;
}

fn par_for_each_fill<F: FnMut(&[u8])>(template: &[u8], alphabet: &[u8], mut f: F) {
    let holes: Vec<usize> = template
        .iter()
        .enumerate()
        .filter(|&(_, &c)| c == b'?')
        .map(|(i, _)| i)
        .collect();

    let mut buf = template.to_vec();
    if holes.is_empty() {
        f(&buf);
        return;
    }
    if alphabet.is_empty() {
        return;
    }

    let mut idx = vec![0usize; holes.len()];
    for &p in &holes {
        buf[p] = alphabet[0];
    }
    loop {
        f(&buf);
        let mut j = holes.len();
        loop {
            if j == 0 {
                return;
            }
            j -= 1;
            idx[j] += 1;
            if idx[j] < alphabet.len() {
                buf[holes[j]] = alphabet[idx[j]];
                break;
            } else {
                idx[j] = 0;
                buf[holes[j]] = alphabet[0];
            }
        }
    }
}

fn smallest_period(s: &[u8]) -> usize {
    let k = (1..=s.len())
        .find(|&k| is_repetition_of(s, k))
        .unwrap_or(s.len());
    k
}

fn is_repetition_of(b: &[u8], k: usize) -> bool {
    b.len() % k == 0 && b.chunks(k).all(|c| c == &b[..k])
}
