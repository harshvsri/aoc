use std::collections::HashMap;

pub fn solve() {
    let puzzle = crate::utils::load_puzzle();

    // Since i need to find the data which is most freq i might use something like a pq.
    let mut map: HashMap<&str, u32> = HashMap::new();
    puzzle.lines().for_each(|val| {
        *map.entry(val).or_default() += 1;
    });

    let mut vals = map.iter().collect::<Vec<_>>();
    vals.sort_unstable_by_key(|&(_, freq)| freq);

    println!(
        "{:?}",
        vals.iter()
            .take(3)
            .map(|(val, _)| val.parse::<u32>().expect("Must be a number"))
            .product::<u32>()
    );
}
