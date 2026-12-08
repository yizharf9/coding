pub fn solution_part2(lines : Vec<String>)->usize{
    let mut num_of_squares : usize = 0;
    
    let forest : Vec<Vec<bool>> = map_forest(lines);

    num_of_squares = count_squares_rotations(&forest );
    
    println!("\ntotal num of squares : {}", num_of_squares);
    return num_of_squares;
}

pub fn solution_part1(lines : Vec<String>)->usize{
    let mut num_of_squares : usize = 0;
    
    let forest : Vec<Vec<bool>> = map_forest(lines);

    num_of_squares = count_squares(&forest );
    
    println!("\ntotal num of squares : {}", num_of_squares);
    return num_of_squares;
}

pub fn count_squares(forest : &Vec<Vec<bool>>)->usize{
    let print_flag : bool = false;
    
    let mut total_count : usize = 0;
    let N : usize = forest.len();
    
    let i : usize = 1;
    let j : usize = 1;
    let n : usize = 3;
    
    for n in 1..N {
        for i in 0..N-n {
            for j in 0..N-n {
            
                let cond : bool = check_square(i,j,n,&forest,print_flag);
                
                if cond {
                    total_count +=1;
                }
            }
        }
    }
    return total_count;
}

pub fn check_square(i:usize,j:usize,n:usize,forest :&Vec<Vec<bool>>,print_flag : bool)->bool{
    let top_left : bool = forest[i][j];
    let bottom_left : bool = forest[i+n][j];
    let top_right : bool = forest[i][j+n];
    let bottom_right : bool = forest[i+n][j+n];
    
    if print_flag {
        println!("({},{}),top_left : {}",i,j,top_left);
        println!("({},{}),bottom_left : {}",i+n,j,bottom_left);
        println!("({},{}),top_right : {}",i,j+n,top_right);
        println!("({},{}),bottom_right : {}\n",i+n,j+n,bottom_right);
    }
    
    let has_square : bool = top_left&&bottom_left&&top_right&&bottom_right;
    if has_square && print_flag {
        println!("found square at ({},{}) with length {}\n",i,j,n);
    }
    return has_square;
}

pub fn count_squares_rotations(forest : &Vec<Vec<bool>>)->usize{
    let print_flag : bool = false;
    let mut total_count : usize = 0;
    let N : usize = forest.len();
    
    for n in 1..N {
        for i in 0..N-n {
            for j in 0..N-n {
            
                let total_square_rotations : usize = check_square_rotations(i,j,n,&forest,print_flag);
                
                total_count +=total_square_rotations;
            }
        }
    }
    
    return total_count;
}

pub fn check_square_rotations(i:usize,j:usize,n:usize,forest :&Vec<Vec<bool>>,print_flag : bool)->usize{
    let mut total_rotations : usize = 0;
    if print_flag {
        println!(" --- checking square at ({},{}) with length {} --- \n",i,j,n);
    }
    
    for k in 0..n {
        let top_left : bool = forest[i][j+k];        // >
        let bottom_left : bool = forest[i+n-k][j];   // ^
        let top_right : bool = forest[i+k][j+n];     // v
        let bottom_right : bool = forest[i+n][j+n-k];// <
        
        if print_flag {
            println!("({},{}),top_left     :{}",i,j+k,top_left);
            println!("({},{}),bottom_left  :{}",i+n-k,j,bottom_left);
            println!("({},{}),top_right    :{}",i,j+n-k,top_right);
            println!("({},{}),bottom_right :{}\n",i+n-k,j+n,bottom_right);
        }
        
        let has_square : bool = top_left&&bottom_left&&top_right&&bottom_right;
        if has_square && print_flag {
            println!("found square at ({},{}) with length {},with rotation {}\n",i,j,n,k);
        }
        if has_square {
            total_rotations += 1
        }
    }
    return total_rotations;
}

pub fn map_forest(lines : Vec<String>)->Vec<Vec<bool>>{
    let n : usize = lines.len();
    let mut forest : Vec<Vec<bool>> = vec![vec![false;n];n];
    
    for i in 0..n{
        let line : String = lines[i].clone();
        for (j,c) in line.chars().enumerate(){
            // println!("({},{}),{}",i,j,c);
            forest[i][j] = c == '#';
        }
    }
    return forest;
}
