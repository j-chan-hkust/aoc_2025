advent_of_code::solution!(7);

pub fn part_one(input: &str) -> Option<u64> {
    let grid: Vec<&str> = input.lines().collect();

    let mut beams: Vec<char> = grid[0].chars().collect();

    let mut count: u64 = 0;
    for i in 1..grid.len(){
        if i%2 == 0{
            for j in 0..beams.len(){
                let mut next_beams: Vec<char> = beams.clone();
                if grid[i][j..j+1] == *"^" && beams[j] == 'S'{
                    next_beams[j-1] = 'S'; 
                    next_beams[j+1] = 'S';
                    next_beams[j] = '.';
                    count += 1
                }
                beams = next_beams;
            }
        }
        
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let grid: Vec<&str> = input.lines().collect();

    let mut beams: Vec<usize> = grid[0].chars().map(|c| if c == 'S' {1} else {0}).collect();

    for i in 1..grid.len(){
        if i%2 == 0{
            for j in 0..beams.len(){
                let mut next_beams: Vec<usize> = beams.clone();
                if grid[i][j..j+1] == *"^" && beams[j] != 0{
                    next_beams[j-1] += beams[j]; 
                    next_beams[j+1] += beams[j];
                    next_beams[j] = 0;      
                }
                beams = next_beams;
            }
        }
    }

    Some(beams.iter().map(|&x| x as u64).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(21));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(40));
    }
}
