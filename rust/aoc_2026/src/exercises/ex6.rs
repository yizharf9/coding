pub fn solution_part1(lines : Vec<String>, print_flag : bool){
    
}

// fn extract_from_line(line : String)->(usize,usize){
//     let line_segments : Vec<&str> = line.split('-').collect();
//     let i : usize = line_segments[0].parse::<usize>().unwrap();
//     let rest : String = line_segments[1].to_string();
//     // println!("{}",i);
//     // println!("{}",rest);
//     let mut adj_list 
//     for j in rest.split(',') {
//         println!("{},{}",i,j);
//     }
// }


struct Network {
    n : usize,
    nodes : Vec<usize>,
    adj_mat : Vec<Vec<bool>>,
}

impl Network {

    pub fn get_adj_list(lines : Vec<String>)->(Vec<(usize,usize)>,usize){
        let mut adj_list : Vec<(usize,usize)> = vec![];
        let mut max : usize = 0;
        for line in lines {
            let adjs : Vec<(usize,usize)> = Network::extract_from_line(line);
            for adj in adjs {
                let i: usize = adj.0;
                let j: usize = adj.1;
                
                let bigger : usize = if i>j {i} else {j} ;
                max = if max>bigger {max} else {bigger} ;
                
                adj_list.push(adj);
            }
        }
        return (adj_list, max);
    }
    
    pub fn extract_from_line(line : String)->Vec<(usize,usize)>{
        let line_segments : Vec<&str> = line.split('-').collect();
        let i : usize = line_segments[0].parse::<usize>().unwrap();
        let rest : String = line_segments[1].to_string();
        let mut adj_list : Vec<(usize,usize)> = vec![];
        for j in rest.split(',') {
            // println!("{},{}",i,j);
            let j : usize = j.parse::<usize>().unwrap();
            adj_list.push((i,j));
        }
        return adj_list;
    }

    pub fn new(lines : Vec<String>)->Self{
        let (adj_list,n) : (Vec<(usize,usize)>,usize) = Network::get_adj_list(lines);
        
        let mut adj_mat : Vec<Vec<bool>> = vec![vec![false;n];n];
        
        for (i,j) in adj_list {
            adj_mat[i][j] = true;
        }
        
        return Network {
            n : n,
            nodes : vec![],
            adj_mat : adj_mat,
        }
    }
    
    
    






    
}
