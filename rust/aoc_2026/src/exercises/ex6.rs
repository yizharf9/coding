use std::collections::{HashSet,HashMap};

pub fn solution_part1(lines : Vec<String>, print_flag : bool){
    let mut network : Network = Network::new(lines);
    println!("4--9--2");
    println!("|  |  |");
    println!("1--6--5");
    println!("|  |  |");
    println!("3--8--7\n");
    
    network.print_nodes();
    // network.print_mat();
    // network.print_grid();
    network.fill_grid_frame();
    
    
    network.print_grid();
    
}

struct Network {
    n : usize,
    node_indices : HashMap<usize,usize>,
    node_ids : Vec<usize>,
    nodes : Vec<Node>,
    mat : Vec<Vec<bool>>,
    grid : Vec<Vec<usize>>,
}

impl Network {

    pub fn get_adj_list(lines : Vec<String>)->Vec<(usize,usize)>{
        let mut adj_list : Vec<(usize,usize)> = vec![];
        for line in lines {
            let adjs : Vec<(usize,usize)> = Network::extract_from_line(line);
            for adj in adjs {
                let i: usize = adj.0;
                let j: usize = adj.1;
                
                adj_list.push(adj);
            }
        }
        return adj_list;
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
        let adj_list : Vec<(usize,usize)> = Network::get_adj_list(lines);
        let mut nodes_map : HashSet<usize> = HashSet::<usize>::new();
        for &(i,j) in adj_list.iter() {
            nodes_map.insert(i);
            nodes_map.insert(j);
        }
        
        let mut node_ids : Vec<usize> = nodes_map.into_iter().collect();
        node_ids.sort();
        let n : usize = node_ids.len();
        
        let mut node_indices : HashMap<usize,usize> = HashMap::<usize,usize>::new();
        for (node_idx,&node_id) in node_ids.iter().enumerate() {
            node_indices.insert(node_id,node_idx);
        }
        
        let mut mat : Vec<Vec<bool>> = vec![vec![false;n];n];
        let mut grid : Vec<Vec<usize>> = vec![vec![0;n.isqrt()];n.isqrt()];
        
        println!("{:?}\n",node_ids);
        println!("{:?}\n",node_indices);
        
        for (u_id,v_id) in adj_list {
            let u_idx : usize = *node_indices.get(&u_id).unwrap();
            let v_idx : usize = *node_indices.get(&v_id).unwrap();
            mat[u_idx][v_idx] = true;
            mat[v_idx][u_idx] = true;
        }
        
        let mut network : Network = Network {
            n : n,
            nodes : vec![],
            node_ids : node_ids.clone(),
            node_indices : node_indices,
            mat : mat,
            grid : grid,
        };
        
        // let mut nodes : Vec<Node> = vec![];
        let mut nodes : Vec<Node> = node_ids.iter().map(|&x| Node::new(x,&network)).collect();
        network.nodes = nodes;
        return network;
    }
    
    pub fn fill_grid_frame(&mut self){
    
        let mut corners : Vec<Node> = vec![];
        let mut frames : Vec<Node> = vec![];
        
        for node in self.nodes.iter() {
            if node.neighbor_ids.len() == 3 {
                frames.push(node.clone());
            } else if node.neighbor_ids.len() == 2 {
                corners.push(node.clone());
                frames.push(node.clone());
            }
        }
        
        let init_corner : &Node = &corners[0];
        
        let right_id : usize = init_corner.neighbor_ids[1];
        let right_idx : &usize = self.node_indices.get(&right_id).unwrap();
        let mut right : &Node = &self.nodes[*right_idx];
        
        let bottom_id : usize = init_corner.neighbor_ids[0];
        let bottom_idx : &usize = self.node_indices.get(&bottom_id).unwrap();
        let mut bottom : &Node = &self.nodes[*bottom_idx];
        
        self.grid[0][0] = init_corner.id;
        self.grid[0][1] = right_id;
        self.grid[1][0] = bottom_id;
        
        for i in 2..self.n.isqrt() {
        
             for &rights_neighbor_id in right.neighbor_ids.iter() {
                let rights_neighbor_idx : &usize = self.node_indices.get(&rights_neighbor_id).unwrap();
                let rights_neighbor : &Node = &self.nodes[*rights_neighbor_idx];
                
                let cond_prev : bool = rights_neighbor_id != self.grid[0][i-2];
                let cond_frame : bool = rights_neighbor.neighbor_ids.len() < 4;
                
                if cond_prev && cond_frame {
                    right = rights_neighbor;
                    self.grid[0][i] = rights_neighbor.id;
                    break;
                }
             }
             
             for &bottoms_neighbor_id in bottom.neighbor_ids.iter() {
                let bottoms_neighbor_idx : &usize = self.node_indices.get(&bottoms_neighbor_id).unwrap();
                let bottoms_neighbor : &Node = &self.nodes[*bottoms_neighbor_idx];
                
                let cond_prev : bool = bottoms_neighbor_id != self.grid[i-2][0];
                let cond_frame : bool = bottoms_neighbor.neighbor_ids.len() < 4;
                
                // println!("current node : {}",bottom.id);
                // println!("current neighbor : {}",bottoms_neighbor.id);
                // println!("different than previous : {}",cond_prev);
                // println!("is frame node : {}\n",cond_frame);
                
                if cond_prev && cond_frame {
                    bottom = bottoms_neighbor;
                    self.grid[i][0] = bottoms_neighbor.id;
                    break;
                }
                
             }
             
            //  panic!("no neighbors found for node with id : {}",right.id);
        }
    }
    
    pub fn fill_grid_frame(&mut self){
    
        let mut corners : Vec<Node> = vec![];
        let mut frames : Vec<Node> = vec![];
        
        for node in self.nodes.iter() {
            if node.neighbor_ids.len() == 3 {
                frames.push(node.clone());
            } else if node.neighbor_ids.len() == 2 {
                corners.push(node.clone());
                frames.push(node.clone());
            }
        }
        
        let init_corner : &Node = &corners[0];
        
        let right_id : usize = init_corner.neighbor_ids[1];
        let right_idx : &usize = self.node_indices.get(&right_id).unwrap();
        let mut right : &Node = &self.nodes[*right_idx];
        
        let bottom_id : usize = init_corner.neighbor_ids[0];
        let bottom_idx : &usize = self.node_indices.get(&bottom_id).unwrap();
        let mut bottom : &Node = &self.nodes[*bottom_idx];
        
        self.grid[0][0] = init_corner.id;
        self.grid[0][1] = right_id;
        self.grid[1][0] = bottom_id;
        
        for i in 2..self.n.isqrt() {
        
             for &rights_neighbor_id in right.neighbor_ids.iter() {
                let rights_neighbor_idx : &usize = self.node_indices.get(&rights_neighbor_id).unwrap();
                let rights_neighbor : &Node = &self.nodes[*rights_neighbor_idx];
                
                let cond_prev : bool = rights_neighbor_id != self.grid[0][i-2];
                let cond_frame : bool = rights_neighbor.neighbor_ids.len() < 4;
                
                if cond_prev && cond_frame {
                    right = rights_neighbor;
                    self.grid[0][i] = rights_neighbor.id;
                    break;
                }
             }
             
             for &bottoms_neighbor_id in bottom.neighbor_ids.iter() {
                let bottoms_neighbor_idx : &usize = self.node_indices.get(&bottoms_neighbor_id).unwrap();
                let bottoms_neighbor : &Node = &self.nodes[*bottoms_neighbor_idx];
                
                let cond_prev : bool = bottoms_neighbor_id != self.grid[i-2][0];
                let cond_frame : bool = bottoms_neighbor.neighbor_ids.len() < 4;
                
                // println!("current node : {}",bottom.id);
                // println!("current neighbor : {}",bottoms_neighbor.id);
                // println!("different than previous : {}",cond_prev);
                // println!("is frame node : {}\n",cond_frame);
                
                if cond_prev && cond_frame {
                    bottom = bottoms_neighbor;
                    self.grid[i][0] = bottoms_neighbor.id;
                    break;
                }
                
             }
             
            //  panic!("no neighbors found for node with id : {}",right.id);
        }
    }
    
    pub fn print_mat(&self) {
        println!("adj. matrix:");
        for row in self.mat.iter() {
            let row : Vec<usize> = row.iter().map(|&x| if x {1} else {0}).collect();
            println!("{:?}",row);
        }
        println!();
    }
    
    pub fn print_grid(&self) {
        println!("grid:");
        for row in self.grid.iter() {
            println!("{:?}",row);
        }
        println!();
    }
    
    pub fn print_nodes(&self) {
        println!("adj. matrix:");
        for node in self.nodes.iter() {
            node.print();
        }
        println!();
    }
    
    
    
}

struct Node {
    id : usize,
    neighbor_ids : Vec<usize>,
    neighbor_indices : Vec<usize>,
}

impl Node {

    pub fn new(id : usize , network : &Network)->Self{
        let mut neighbor_ids : Vec<usize> = vec![];
        let mut neighbor_indices : Vec<usize> = vec![];
        
        let u_idx : usize  = *network.node_indices.get(&id).unwrap();
        
        for (v_idx,uv) in network.mat[u_idx].iter().enumerate() {
            if *uv {
                neighbor_indices.push(v_idx);
                let v_id : usize = *network.node_ids.get(v_idx).unwrap();
                neighbor_ids.push(v_id);
            }
        }
        
        return Node {
            id : id,
            neighbor_ids : neighbor_ids,
            neighbor_indices : neighbor_indices,
        }
    }
    
    pub fn print(&self){
        println!("node with id : {} has neighbors : {:?}",self.id,self.neighbor_ids);
    }
}

impl Clone for Node {
    fn clone(&self)->Node{
        return Node {
            id : self.id.clone(),
            neighbor_ids : self.neighbor_ids.clone(),
            neighbor_indices : self.neighbor_indices.clone(),
        }
    }
}

