advent_of_code::solution!(5);

pub fn part_one(input: &str) -> Option<u64> {
    let parts: Vec<&str> = input.split("\n\n").collect();
    let a = parts[0];
    let b = parts[1];

    let ranges: Vec<(u64,u64)> = a
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.split("-").collect();
            (parts[0].parse().unwrap(), parts[1].parse().unwrap())
        })
        .collect();

    let values: Vec<u64> = b.lines()
        .map(|line|{
            line.parse().unwrap()
        })
        .collect();

    let mut count: u64 = 0;
    for value in values{
        for range in &ranges{
            if value >= range.0 && value <= range.1{
                count += 1;
                break;
            }
        }
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let a: &str = input.split("\n\n").next().unwrap();

    let mut ranges: Vec<(u64,u64)> = a
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.split("-").collect();
            (parts[0].parse().unwrap(), parts[1].parse().unwrap())
        })
        .collect();
    
    ranges.sort_by(|a,b| a.0.cmp(&b.0)); //sorts by min value of the interval

    let mut count: u64 = 0;
    let mut start: u64 = 0;
    for range in ranges{
        if start > range.1{ // already counted the next range, continue
            continue;
        }else if start < range.0{
            start = range.0
        }

        count += range.1-start+1;
        start = range.1+1;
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
        assert_eq!(result, Some(14));
    }
}
