use std::fs;

fn main() {
    let content = fs::read_to_string("input/4.txt").unwrap();
    let lines: Vec<&str> = content.lines().collect();
    let mut result = 1;
    for line in &lines[11..12] {
        println!("line = {line}");
        result *= find_smallest_instruction_count(line);
    }
    println!("result = {result}");
}

fn find_smallest_instruction_count(line: &str) -> u16 {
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

    par_for_each_fill(&u8_trimmed_line, &u8_alphabet, |i| {
        println!(
            "{:>16} | {}",
            "-> f",
            i.iter().map(|&c| c as char).collect::<String>()
        )
    });
    1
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

// pub fn par_for_each_arrangement<F: Fn(&[u8]) + Sync>(alphabet: &[u8], n: usize, f: F) {
//     let k = alphabet.len() as u64;
//     let total = k
//         .checked_pow(n as u32)
//         .expect("trop d'arrangements pour un u64");
//     (0..total).into_par_iter().for_each_init(
//         || vec![0u8; n],
//         |buf, mut i| {
//             for slot in buf.iter_mut().rev() {
//                 *slot = alphabet[(i % k) as usize];
//                 i /= k;
//             }
//             f(buf)
//         },
//     );
// }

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
    println!(
        "=== init : {} trous aux positions {:?} ===",
        holes.len(),
        holes
    );
    show_state("init", &buf, &holes, &idx, None);
    loop {
        println!("application f");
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
                show_state(&format!("incr trou {j}"), &buf, &holes, &idx, Some(j));
                break;
            } else {
                idx[j] = 0;
                buf[holes[j]] = alphabet[0];
                show_state(&format!("retenue trou {j}"), &buf, &holes, &idx, Some(j));
            }
        }
    }
}

/// Affiche l'état courant : le buffer, une ligne de repères sous les trous
/// (`^` = trou en cours de modification, `.` = autre trou) et les indices.
fn show_state(label: &str, buf: &[u8], holes: &[usize], idx: &[usize], current: Option<usize>) {
    let line: String = buf.iter().map(|&c| c as char).collect();
    let marks: String = (0..buf.len())
        .map(|p| match holes.iter().position(|&h| h == p) {
            Some(k) if Some(k) == current => '^',
            Some(_) => '.',
            None => ' ',
        })
        .collect();
    let idx_str = idx
        .iter()
        .enumerate()
        .map(|(k, i)| {
            if Some(k) == current {
                format!("[{i}]")
            } else {
                i.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    println!("{label:>16} | {line}");
    println!("{:>16} | {marks}", "");
    println!("{:>16} | idx: {idx_str}", "");
}
