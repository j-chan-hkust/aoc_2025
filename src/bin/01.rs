advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {

    let mut position: i64 = 50;
    let mut count: u64 = 0;

    for line in input.lines() {
        let mut chars = line.chars();
        let dir: char = chars.next().unwrap();
        let num: i64 = chars.collect::<String>().parse().unwrap();

        match dir {
            'L' => position -= num,
            'R' => position += num,
            _ => {}
        }
        
        position = position % 100;

        if position == 0 {
            count += 1;
        }
    }    
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut pos: i64 = 50;
    let mut count: u64 = 0;

    for line in input.lines() {
        let mut chars = line.chars();
        let dir = chars.next().unwrap();
        let steps: i64 = chars.collect::<String>().parse().unwrap();

        let step = if dir == 'L' { -1 } else { 1 };

        for _ in 0..steps {
            pos = (pos + step).rem_euclid(100);
            if pos == 0 {
                count += 1;
            }
        }
    }
    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }
}
