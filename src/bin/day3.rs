use std::fs;

fn main() {
    let content = fs::read_to_string("input/3.txt").unwrap();
    let lines: Vec<&str> = content.lines().collect();
    let nrows = lines.len();
    let ncols = lines[0].chars().count();

    let mut forest: Vec<Vec<bool>> = vec![vec![false; ncols]; nrows];
    for i in 0..nrows {
        let mut chars = lines[i].chars();
        for j in 0..ncols {
            let c = chars.next().unwrap();
            match c {
                '#' => forest[i][j] = true,
                '.' => forest[i][j] = false,
                other => panic!("unexpected character {other} (coords {i},{j})"),
            }
        }
    }

    let mut nb_squares = 0u64;
    let mut nb_slanted_squares = 0u64;
    for i in 0..nrows {
        for j in 0..ncols {
            if forest[i][j] {
                check_straight_squares(&mut nb_squares, &forest, i, j);
                check_slanted_squares(&mut nb_slanted_squares, &forest, i, j);
            }
        }
    }
    // print_forest(forest);
    println!("nb squares = {nb_squares}");
    println!("nb slanted squares = {nb_slanted_squares}");
    println!("sum = {}", nb_slanted_squares + nb_squares);
}

fn check_straight_squares(nb_squares: &mut u64, forest: &Vec<Vec<bool>>, i: usize, j: usize) {
    let nrows = forest.len();
    let ncols = forest[0].len();
    for j2 in j + 1..ncols {
        let distance = j2 - j;
        if i + distance >= nrows {
            break;
        }
        if forest[i][j2] {
            let lower_left_vertex = forest[i + distance][j];
            let lower_right_vertex = forest[i + distance][j2];
            if lower_left_vertex && lower_right_vertex {
                *nb_squares += 1;
            }
        }
    }
}

fn check_slanted_squares(nb_squares: &mut u64, forest: &Vec<Vec<bool>>, i: usize, j: usize) {
    let nrows = forest.len();
    let ncols = forest[0].len();
    for i2 in i + 1..nrows {
        for j2 in j + 1..ncols {
            if forest[i2][j2] {
                let h_distance = j2 - j;
                let v_distance = i2 - i;
                if j.checked_sub(v_distance).is_none()
                    || i + h_distance >= nrows
                    || i2 + h_distance >= nrows
                    || j2.checked_sub(v_distance).is_none()
                {
                    break;
                }
                let lower_left_vertex = forest[i + h_distance][j - v_distance];
                let lower_right_vertex = forest[i2 + h_distance][j2 - v_distance];
                if lower_left_vertex && lower_right_vertex {
                    *nb_squares += 1;
                }
            }
        }
    }
}
