use std::collections::HashSet;

pub fn solve() {
    let data =
        std::fs::read_to_string("input.txt").expect("File must be present in the root directory.");

    let bound = data.trim().lines().count();
    fn is_valid((x, y): (usize, usize), bound: usize) -> bool {
        x < bound && y < bound
    }

    let mut trees = Vec::new();
    for (row, line) in data.lines().enumerate() {
        for (col, char) in line.chars().enumerate() {
            if char == '#' {
                trees.push((row, col));
            }
        }
    }
    let tree_set = trees.iter().collect::<HashSet<_>>();

    let mut square_count = 0;

    for curr in 0..trees.len() {
        let (x1, y1) = trees[curr];
        for next in curr + 1..trees.len() {
            let (x2, y2) = trees[next];
            // We want to be on same row.
            if x2 != x1 {
                break;
            }
            let delta = y2 - y1;

            // Check if such points exists.
            let p1 = (x1 + delta, y1);
            let p2 = (x2 + delta, y2);

            if (is_valid(p1, bound) && is_valid(p2, bound))
                && (tree_set.contains(&p1) && tree_set.contains(&p2))
            {
                square_count += 1;
            }
        }
    }
    println!("{square_count}");
}
