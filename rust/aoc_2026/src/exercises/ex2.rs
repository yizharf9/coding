use crate::utils;
use std::collections::HashMap;
// roygbv

pub fn solution_part1(lines : Vec<String>)->usize{
    let mut total_distance : usize = 0;
    let line : &String = &lines[0];
    let dict : HashMap<char,usize> = HashMap::from([
        ('r',0),('o',1),('y',2),('g',3),('b',4),('v',5),
    ]);    
    
    let mut current : char = 'r';
    for next in line.chars(){
        let distance : usize = dist(&current, &next,&dict);
        current = next.clone();
        total_distance += distance;
    }
    println!("total distance of \"{}...\" is {}",&line[0..4], total_distance);
    return total_distance;
}

pub fn solution_part2(lines : Vec<String>)->usize{
    let mut total_distance : usize = 0;
    let line : &String = &lines[0];
    let dict : HashMap<char,usize> = HashMap::from([('r',0),('o',1),('y',2),('g',3),('b',4),('v',5),]);
    let counter : HashMap<char,usize> = count_elements(line);
    println!();
    let total_distance : usize = max_dist_sequence(dict,counter);
    println!();
    println!("total distance of \"{}...\" is {}",&line[0..4], total_distance);
    
    return total_distance;
}

pub fn dist(colour1:&char, colour2:&char,dict: &HashMap<char,usize>)->usize{
    let mut distance : usize = 0;
    let idx1 : usize = *dict.get(colour1).unwrap();
    let idx2 : usize = *dict.get(colour2).unwrap();
    if idx1 < idx2 {
        distance = idx2 - idx1;
    } else if idx1 > idx2{
        distance = idx2 + (6 - idx1);
    } else {
        distance = 6;
    }
    return distance;
}

pub fn print_colour_cycle(colour1 : &char,colour2 : &char){
    let colour_cycle = String::from("roygbvroygbv");
    for c in colour_cycle.chars(){
        if c == *colour1 {
            println!("{}<=1",c);
        }
        else if c == *colour2 {
            println!("{}<=2",c);
        }
        else{
            println!("{}",c);
        }
    }
}

pub fn count_elements(content : &String)->HashMap<char,usize>{
    let mut counter : HashMap<char,usize> = HashMap::<char,usize> ::new();
    
    for c in content.chars(){
        match counter.get(&c){
            Some(val)=>{
                counter.insert(c,val+1);
            },
            None => {
                counter.insert(c,1);
            }
        }
    }
    return counter;
}

pub fn max_dist_sequence(dict : HashMap<char,usize>,counter: HashMap<char,usize>)->usize{
    let mut total_distance : usize = 0;
    let mut kv_pairs : Vec<(char,usize)> = Vec::new();
    
    let mut current_c : char = 'r';
    
    
    for next_c in "rvbgyo".chars(){
        match counter.get(&next_c){
            Some(val)=>{
                let dist_between : usize = dist(&current_c,&next_c,&dict);
                let dist_repeating : usize = 6*(val-1);
                total_distance += dist_between + dist_repeating;
                println!("added {} between {} and {}, added {} for repeatition = {}",dist_between,next_c,current_c,dist_repeating,dist_between + dist_repeating);
                current_c = next_c;
            },
            None=>()
        }
    }
    return total_distance ;
}

pub fn factorial(n : i32)->i32{
    if n <= 1 {
        return 1;
    }
    return n * factorial(n-1);
}
