use itertools::{self, Itertools};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    Some(numbers_sorted_by_counts(input).iter().tail(3).product())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(numbers_sorted_by_counts(input).iter().take(3).product())
}

fn numbers_sorted_by_counts(input: &str) -> Vec<u64> {
    input
        .lines()
        .flat_map(|i| i.parse::<u64>())
        .counts()
        .iter()
        .sorted_by_key(|&(_k, c)| c )
        .map(|(&k, _c)| k)
        .collect_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
