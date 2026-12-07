pub fn solution_part1(lines : Vec<String>)->usize{
    let num_of_squares : usize = 0;
    
    let forest : Vec<Vec<bool>> = map_forest(lines);

    
    
    return num_of_squares;
}


pub fn count_squares(forest_slice : &mut Vec<Vec<bool>>,total : usize)->usize{
    if forest_slice.len() <= 2 {
        return 
        forest_slice.0.0&&
        forest_slice.1.0&&
        forest_slice.0.1&&
        forest_slice.1.1
    }
    for i in 0..2 {
        for j in 0..2 {
            // let smaller_forest_slice : &mutVec<Vec<bool>> = forest_slice[0..]
            println!("{},{}",i,j);
        }
    }
    return 0;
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
