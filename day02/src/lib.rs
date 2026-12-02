pub fn part1(input: &str) -> u32 {
    let mut res: u32 = 0;
    const WAYPOINTS: &str = "roygbv";
    let mut postion: u32 = 0;

    let mut program = input.trim().chars();
    while let Some(next_waypoint) = program.next() {
        let next_position = WAYPOINTS.find(next_waypoint).unwrap() as u32;
        if next_position > postion {
            res += next_position - postion;
        } else if next_position == postion {
            res += 6;
        } else {
            res += 6 - postion + next_position;
        }
        postion = next_position;
    }
    res
}

pub fn part2(input: &str) -> u32 {
    let mut res: u32 = 0;
    const WAYPOINTS: &str = "roygbv";
    let sort_order = |c: char| match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => 6,
    };

    let mut program: Vec<char> = input.trim().chars().collect();
    program.sort_by_key(|c| sort_order(*c));
    let mut new_program = program.iter();
    //println!("{program:?}");
    let mut postion: u32 = 0;

    while let Some(next_waypoint) = new_program.next() {
        let next_position = WAYPOINTS.find(*next_waypoint).unwrap() as u32;
        if next_position > postion {
            res += next_position - postion;
        } else if next_position == postion {
            res += 6;
        } else {
            res += 6 - postion + next_position;
        }
        postion = next_position;
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1_part1() {
        assert_eq!(part1("obbvb"), 16);
    }

    #[test]
    fn example_2_part1() {
        assert_eq!(part1("roygbv"), 11);
    }
    #[test]
    fn example_3_part1() {
        assert_eq!(part1("vbgyor"), 30);
    }
    #[test]
    fn example_4_part1() {
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn example_1_part2() {
        assert_eq!(part2("vrvbvg"), 33)
    }

    #[test]
    fn example_2_part2() {
        assert_eq!(part2("groovyyoyo"), 55)
    }

    #[test]
    fn example_3_part2() {
        assert_eq!(part2("roygbvroygbvroygbv"), 103)
    }
}
