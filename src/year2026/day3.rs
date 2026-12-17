pub fn solve() {
    let data =
        std::fs::read_to_string("input.txt").expect("File must be present in the root directory.");

    let mut trees = Vec::new();
    for (row, line) in data.lines().enumerate() {
        for (col, char) in line.chars().enumerate() {
            if char == '#' {
                trees.push((row as i32, col as i32));
            }
        }
    }
    let tree_set = trees.iter().collect::<std::collections::HashSet<_>>();

    let mut square_count = 0;
    for curr in 0..trees.len() {
        let (x1, y1) = trees[curr];
        for next in curr + 1..trees.len() {
            let (x2, y2) = trees[next];
            if y2 <= y1 {
                continue;
            }

            let (dr, dc) = (x2 - x1, y2 - y1);
            let (x3, y3) = (x2 + dc, y2 - dr);
            let (x4, y4) = (x1 + dc, y1 - dr);

            if tree_set.contains(&(x3, y3)) && tree_set.contains(&(x4, y4)) {
                square_count += 1;
            }
        }
    }
    println!("{square_count}");
}
