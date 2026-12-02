use itertools::Itertools;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let mut big_steps = 0;
    let mut last_way = Waypoint::R;
    for w in input.chars().flat_map(parse) {
        big_steps += step(last_way, w);
        last_way = w;
    }
    Some(big_steps * Waypoint::LEN + last_way as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut counts = input.chars().flat_map(parse).counts();
    let mut last_way = Waypoint::R;
    let mut prev_way = None;
    let mut steps = 0;
    while !counts.is_empty() {
        let c = counts.remove(&last_way).unwrap_or(0) as u64;
        // println!("Next is {last_way:?} with count {c}");
        steps += prev_way
            .map(|p| dist(p, last_way) + (c - 1) * Waypoint::LEN)
            .unwrap_or(c * Waypoint::LEN);
        if let Some(next_way) = counts.keys().max_by_key(|&&w| dist(last_way, w)) {
            prev_way = Some(last_way);
            last_way = *next_way;
        }
    }
    Some(steps)
}

// red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
enum Waypoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Waypoint {
    const LEN: u64 = 6;
}

fn parse(c: char) -> Option<Waypoint> {
    use crate::Waypoint::*;
    match c {
        'r' => Some(R),
        'o' => Some(O),
        'y' => Some(Y),
        'g' => Some(G),
        'b' => Some(B),
        'v' => Some(V),
        _ => None,
    }
}

fn step(current: Waypoint, next: Waypoint) -> u64 {
    if current < next { 0 } else { 1 }
}

fn dist(current: Waypoint, next: Waypoint) -> u64 {
    (next as i32 - current as i32).rem_euclid(Waypoint::LEN as i32) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two("rybryb"), Some(32));
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
