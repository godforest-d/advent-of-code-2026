use std::collections::HashMap;
fn get_counts(input: &str) -> HashMap<u32, u32> {
    let ids: Vec<u32> = input
        .lines()
        .map(|f| f.trim().parse::<u32>().expect("Invalid number!"))
        .collect();
    let mut counts: HashMap<u32, u32> = HashMap::new();

    for id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}

pub fn part1(input: &str) -> u64 {
    let mut res: u64 = 1;
    let counts = get_counts(input);
    let mut entries: Vec<_> = counts.iter().collect();

    // Absteigend nach Wert sortieren
    entries.sort_unstable_by(|a, b| b.1.cmp(a.1));

    // Höchstens drei Einträge behalten
    entries.truncate(3);
    for (id, _) in &entries {
        res *= u64::from(**id);
    }
    res
}

pub fn part2(input: &str) -> u64 {
    let mut res: u64 = 1;
    let counts = get_counts(input);
    let mut entries: Vec<_> = counts.iter().collect();

    // Absteigend nach Wert sortieren
    entries.sort_unstable_by(|a, b| a.1.cmp(b.1));

    // Höchstens drei Einträge behalten
    entries.truncate(3);
    for (id, _) in &entries {
        res *= u64::from(**id);
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../input/example.txt"); // relativ zur Datei!

    #[test]
    fn example_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    fn example_part2() {
        assert_eq!(part2(EXAMPLE), 193050)
    }
}
