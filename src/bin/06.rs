advent_of_code::solution!(6);

fn transpose<T: Clone>(grid: Vec<Vec<T>>) -> Vec<Vec<T>> {
    if grid.is_empty() || grid[0].is_empty() {
        return vec![];
    }
    
    let rows = grid.len();
    let cols = grid[0].len();
    
    (0..cols)
        .map(|col| {
            (0..rows)
                .map(|row| grid[row][col].clone())
                .collect()
        })
        .collect()
}


pub fn part_one(input: &str) -> Option<u64> {
    let grid: Vec<Vec<&str>> = input.lines()
                                    .map(|line|line.split_whitespace().collect())
                                    .collect();
    
    let t_grid: Vec<Vec<&str>> = transpose(grid);

    let mut count: u64 = 0;
    for mut line in t_grid{
        let operator: char = line.pop().unwrap().parse().unwrap();
        
        if operator == '*'{
            let mut product: u64 = 1;
            for item in line{
                product *= item.parse::<u64>().unwrap();
            }
            count += product
        } else {
            let mut sum: u64 = 0;
            for item in line{
                sum += item.parse::<u64>().unwrap();
            }
            count += sum
        }
        
    }

    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid: Vec<Vec<char>> = input.lines()
        .map(|line|line.chars().collect())
        .collect();

    let t_grid: Vec<Vec<char>> = transpose(grid);

    let t_grid_strings: Vec<String> = t_grid.iter()
        .map(|line|line.iter().collect())
        .collect();

    let t_grid_strings_groupings: Vec<Vec<String>> = t_grid_strings
        .split(|line| line.trim().is_empty())
        .map(|group|group.to_vec())
        .collect();

    let mut count: u64 = 0;

    for mut group in t_grid_strings_groupings{
        let last: &String = group.get(0).unwrap();
        let operator: char = last.chars().last().unwrap();
        let mut value: u64 = last.chars().filter(|c|c.is_numeric())
            .collect::<String>().parse().unwrap();

        if operator == '*'{
            for number in group.into_iter().skip(1){
                value *= number.trim().parse::<u64>().unwrap();
            }
        }else{
            for number in group.into_iter().skip(1){
                value += number.trim().parse::<u64>().unwrap();
            }
        }
        count += value
    }

    Some(count) 
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4277556));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(3263827));
    }
}
