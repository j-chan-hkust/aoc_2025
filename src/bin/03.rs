advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let banks: Vec<&str> = input.lines().collect();
    let mut count:u64 = 0;
    for bank in banks{
        let largest: char = bank.chars().max().unwrap();
        let pos: usize = bank.chars().position(|c| c == largest).unwrap();

        if pos == bank.len()-1{ // it's at the end
            let largest_2: char = bank.chars().take(pos).max().unwrap();
            let result: u64 = format!("{}{}",largest_2,largest).parse().unwrap();
            count += result;
        }else{// not at the end
            let largest_2:char = bank.chars().skip(pos+1).max().unwrap();
            let result: u64 = format!("{}{}",largest,largest_2).parse().unwrap();
            count += result;
        }
    }
    Some(count)
}

fn get_largest_and_substring(input: &str,digit: usize) -> (char, &str){
    let mut largest: char = input.chars().max().unwrap();
    let mut pos: usize = input.chars().position(|c| c == largest).unwrap();
    while pos > input.len()-digit{
        largest = input.chars().take(pos).max().unwrap();
        pos = input.chars().position(|c| c == largest).unwrap();
    }
    (largest, &input[pos+1..])
}

pub fn part_two(input: &str) -> Option<u64> {
    let banks: Vec<&str> = input.lines().collect();
    let mut count:u64 = 0;
    for bank in banks{
        let mut digit: usize = 12;
        let mut substr: &str = bank;
        let mut result: String = "".to_string();
        while digit>0{
            let largest: char;
            (largest,substr) = get_largest_and_substring(substr, digit);
            result = format!("{}{}", result, largest);
            digit -= 1;
        }
        let num: u64 = result.parse().unwrap();
        count += num;
    }

    Some(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(357));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3121910778619));
    }
}
