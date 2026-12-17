use std::{cmp::Reverse, collections::HashMap};

pub fn solve() {
    let data =
        std::fs::read_to_string("test.txt").expect("File must be present in the root directory.");

    let color_band = HashMap::from([('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5), ('r', 6)]);
    let mut arranged_path = data.trim().chars().collect::<Vec<_>>();
    arranged_path.sort_unstable_by_key(|color| Reverse(color_band[&color]));

    let mut step_count = 0;
    arranged_path.iter().for_each(|color| {
        let curr = step_count % color_band.len();
        let next = color_band[&color];

        // step_count += if curr == next % color_band.len() {
        //     color_band.len()
        // } else {
        //     (next + color_band.len() - curr - 1) % color_band.len() + 1
        // }
        step_count += (next + color_band.len() - curr - 1) % color_band.len() + 1; // always 1..=6
    });
    println!("Steps taken: {step_count}")
}
