use crate::utils::Counter;
use std::str::Chars;
use std::collections::HashMap;
use std::hash::Hash;
use std::fmt;

// roygbv

pub fn solution_part1(lines : Vec<String>, print_flag : bool)->usize{
    let mut total_num_of_instructions : usize = 0;  
    for line in lines{
        println!();
        
        let barcode : &String = &line;
        let subs : &str = "ovbg" ;
        
        let indices : Vec<usize> = find_indices(barcode);
        
        let (num_of_instructions,full_solution) : (usize,String) = assign_indices(barcode,indices,print_flag);
        if print_flag{
            println!("barcode :       {}",barcode);
            println!("{} : {}",num_of_instructions,full_solution);
            
        }
    }
    return total_num_of_instructions;
}

fn assign_indices(barcode : &str, indices : Vec<usize>,print_flag : bool)->(usize,String){
    if indices.len() == 0 {
        return (1,"r".repeat(barcode.len()));
    }
    let max_length : usize = indices[indices.len()-1];
    if print_flag{
        println!("indices :       {:?}",indices);
    }
    
    for l in 1..max_length+1 {
        let moded_indices : Vec<usize> = indices.iter().map(|x| x%l).collect();
        let barcode_chars : Vec<char> = barcode.chars().collect();
        let counter : Counter<usize> = Counter::new(&moded_indices);
        
        if counter.all_unique() {
            if print_flag{
                println!("indices mod {} : {:?}",l,moded_indices);
                println!("possible solution!");
            }
            let mut partial_solution : Vec<char> = vec!['?'; l];
            
            for (i,j) in indices.iter().zip(moded_indices.iter()) {
                partial_solution[*j] = barcode_chars[*i];
            }
            
            let num_of_instructions = fill_erased(&mut partial_solution,print_flag);
            let full_solution : String  = partial_solution.into_iter().collect();
            if Solves(barcode,&full_solution){
                return (num_of_instructions,full_solution);
            }
        }
    }
    return (0,"".to_string());
}

fn fill_erased(partial_solution : &mut Vec<char>, print_flag : bool)->usize{
    let m : usize = partial_solution.len();
    let mut current : char = partial_solution[m-1];
    let mut counter : usize = 0;
    
    for i in 0..m-1 {
        let next : &mut char = &mut partial_solution[i+1];
        if *next == '?' && current != '?' {
            *next = current
        } else if *next != current {
            current = *next
        }
    }
    
    for i in (1..m).rev() {
        let next : &mut char = &mut partial_solution[i-1];
        if *next == '?' && current != '?' {
            *next = current
        } else if *next != current {
            current = *next;
            counter +=1;
        }
    }
    
    return counter;
}

fn find_indices(barcode : &str)->Vec<usize>{
    let mut indices : Vec<usize> = vec![];
    let barcode_chars : Vec<(usize,char)> = barcode.chars().enumerate().collect();
    
    for (i,c) in barcode_chars {
        if c != '?' {
            indices.push(i);
        }
    }
    return indices;
}

fn Solves(barcode : &str, subs : &str)->bool{
    let barcode_chars : Vec<char> = barcode.chars().collect();
    let full_solution : Vec<char> = complete_full_length(barcode.len(), subs).chars().collect();
    
    for i in 0..barcode_chars.len(){
        
        let c1 : char = barcode_chars[i];
        let c2 : char = full_solution[i];
        
        if c1 != c2 && c1 != '?' {
           return false; 
        }
    }
    return true;
}

fn complete_full_length(Length : usize, slice : &str)->String{
    let length : usize = slice.len();
    let mut counter : usize = 0;
    let mut base_str : String = String::from("");
    while (counter*length < Length){
        base_str.push_str(slice);
        counter += 1;
    }
    let full_str : String = base_str[0..Length].to_string();
    return full_str;
}
