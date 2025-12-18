advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    // it's relatively easy to generate a list of all repeated ids - the density decreases by a factor of 100
    // i.e. for a 10^4 4 digit numbers, there are only 10^2 ids for 10^6, there are only 10^3 ids.
    // from any starting point of a range, you can generate a list of all ids, and then stop when the list exceeds the range

    let mut count: u64 = 0;

    for range in input.split(","){
        
        let mut parts = range.split("-");

        let min: u64 = parts.next().unwrap().trim().parse().unwrap();
        let max: u64 = parts.next().unwrap().trim().parse().unwrap();

        for i in min..max+1{
            let s: String = i.to_string();

            if s.len() % 2 == 0{
                if s[..s.len()/2] == s[s.len()/2..]{
                    count += i
                }
            }

        }
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut count: u64 = 0;

    for range in input.split(","){
        
        let mut parts = range.split("-");

        let min: u64 = parts.next().unwrap().trim().parse().unwrap();
        let max: u64 = parts.next().unwrap().trim().parse().unwrap();

        '_number: for i in min..max+1{
            let s: String = i.to_string();
            let len: usize = s.len();
            '_divisor: for j in 1..len{
                if len % j == 0{
                    for k in 0..len/j-1{
                        if s[k*j..(k+1)*j] != s[(k+1)*j..(k+2)*j]{
                            continue '_divisor;
                        }
                    }
                    count += i;
                    continue '_number;
                }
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
        assert_eq!(result, Some(1227775554));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4174379265));
    }
}
