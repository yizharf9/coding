use std::str::Chars;
// roygbv

pub fn solution_part1(lines : Vec<String>, print_flag : bool)->usize{
    let barcode : &String = &lines[3];
    if print_flag {
        println!("initial barcode : {}",barcode);
    }
    
    let num_of_instructions : usize = 0;
    let Length : usize = barcode.len();
    
    match_longest_prefix(barcode, print_flag);
    
    return num_of_instructions;
}

pub fn match_longest_prefix(barcode : &str,print_flag : bool){
    let length : usize = barcode.len();
    let half_length : usize = length/2;
    let barcode_bytes : &[u8] = barcode.as_bytes();
    
    for i in 0..half_length {
        let idx : usize = length-1 - i ;
        let c : char = barcode_bytes[idx] as char;
        
        
        if print_flag {
            println!("{}",c);
        }
    }
    
    if print_flag {
        println!("half length of {} is {}",length,half_length);
    }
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
