advent_of_code::solution!(4);

fn is_valid(x:usize, y: usize, grid: &Vec<Vec<char>>) -> bool {
    let mut count = 0;
    let x_start = x.saturating_sub(1);
    let y_start = y.saturating_sub(1);

    for i in x_start..x+2{
        for j in y_start..y+2{
            if i == x && j == y{
                continue
            } else if i==grid.len() || j == grid[0].len(){
                continue
            }

            if grid[i][j] == '@'{
                count += 1
            }
        }
    }
    count<4
}

pub fn part_one(input: &str) -> Option<u64> {
    let grid: Vec<Vec<char>> = input.lines()
                                    .map(|x|x.chars().collect())
                                    .collect();
    
    let mut count: u64 = 0;
    for i in 0..grid.len(){
        for j in 0..grid[0].len(){
            if grid[i][j] == '@'{
                if is_valid(i, j, &grid){
                    count += 1
                }
            }
        }
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid: Vec<Vec<char>> = input.lines()
                                    .map(|x|x.chars().collect())
                                    .collect();
    let mut count: u64 = 0;

    let mut changed: bool = true; 
    '_while: while changed{
        changed = false;
        'outer: for i in 0..grid.len(){
            for j in 0..grid[0].len(){
                if grid[i][j] == '@'{
                    if is_valid(i, j, &grid){
                        count += 1;
                        grid[i][j] = '.';
                        changed = true
                    }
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
        assert_eq!(result, Some(13));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(43));
    }
}
