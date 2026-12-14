use crate::utils::Counter;
use std::str::Chars;
use std::collections::HashMap;
use std::hash::Hash;
use std::fmt;

// roygbv

pub fn solution_part1(lines : Vec<String>, print_flag : bool)->usize{
    let mut total_num_of_instructions : usize = 0;  
    for line in lines{
        // let line : String = lines[5].clone();
        let barcode : &String = &line;
        let L : usize = barcode.len();
        let barcode_chars : Vec<char> = barcode.chars().collect();
        
        let (l,pattern) = fill_pattern(barcode);
        
        total_num_of_instructions += l;
        
        if print_flag{
            println!("\nbarcode :              {}",barcode);
            println!("pattern :              {:?}",pattern);
            println!("min instructions :     {:?}",l);
        }
    }
    println!("total_num_of_instructions :       {}",total_num_of_instructions);
    return total_num_of_instructions;
}

pub fn solution_part2(lines : Vec<String>, print_flag : bool)->usize{
    let mut total_num_of_instructions : usize = 0; 
    let barcode : String = construct_barcode(lines);
    
    let L : usize = barcode.len();
    let barcode_chars : Vec<char> = barcode.chars().collect();
    
    let (l,pattern) = fill_pattern(&barcode);
    
    total_num_of_instructions += l;
    
    if print_flag{
        println!("\nbarcode :              {}",barcode);
        println!("pattern :              {:?}",pattern);
        println!("min instructions :     {:?}",l);
    }

    println!("total_num_of_instructions :       {}",total_num_of_instructions);
    return total_num_of_instructions;
}

fn construct_barcode(lines : Vec<String>)->String{

    let mut barcode : String = "".to_string();
    for line in lines {
        barcode += &line;
    }
    return barcode;
}

fn fill_pattern(barcode : &str)->(usize,Vec<char>){
    let L : usize = barcode.len();
    let barcode_chars : Vec<char> = barcode.chars().collect();
    for l in 1..L+1 {
        let mut current_pattern : Vec<char> = vec!['?';l];
        let mut valid : bool = true;
        let mut only_question_marks : bool = true;
        for i in 0..L {
            let c : char = barcode_chars[i];
            // println!("{:?}",c);
            
            if current_pattern[i%l] == '?' && c != '?'{
                current_pattern[i%l] = c ;
                only_question_marks = false;
            } else if current_pattern[i%l] != c && c != '?'{
                valid = false;
                break;
            }
        }
        if only_question_marks {
            return (1,current_pattern);
        } else if valid {
            return (l,current_pattern);
        }
    }
    return (L,barcode_chars);
}
