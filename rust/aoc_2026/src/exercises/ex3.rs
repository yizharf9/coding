


pub fn solution_part1(lines : Vec<String>)->usize{
    let mut num_of_squares : usize = 0;
    
    let forest : Vec<Vec<bool>> = map_forest(lines);

    num_of_squares = count_squares(&forest );
    
    println!("{}", num_of_squares);
    return num_of_squares;
}


pub fn count_squares(forest_slice : &Vec<Vec<bool>>)->usize{
    let mut total_count : usize = 0;
    let N : usize = forest_slice.len();
    
    for n in 2..N-1 {
        for i in 0..n-1 {
            for j in 0.. {
                let cond : bool = 
                forest_slice[0][0] &&
                forest_slice[n-1][0] &&
                forest_slice[0][n-1] &&
                forest_slice[n-1][n-1] ;
                
                if cond {
                    total_count +=1;
                }
            }
        }
    }
    return total_count;
}


pub fn map_forest(lines : Vec<String>)->Vec<Vec<bool>>{
    let n : usize = lines.len();
    let mut forest : Vec<Vec<bool>> = vec![vec![false;n];n];
    println!("n = {}",n);
    
    for i in 0..n-1{
        let line : String = lines[i].clone();
        for (j,c) in line.chars().enumerate(){
            forest[i][j] = c == '#';
        }
    }
    return forest;
}
