use std::fs::{File,read_to_string};
use std::fs;
use std::io::{self, BufRead, BufReader};


pub fn address_to_string(address : &str)->Vec<String>{
    let file = match File::open(address){
        Err(e) => {println!("{}",e);}
        Ok(val) => {val;}
    };
    let content : String = match fs::read_to_string(address){
        Err(e) => {
            println!("{}",e);
            String::from("")
        },
        Ok(val) => val
    };
    let mut lines : Vec<String> = Vec::new();

    for line in content.lines() {
        // println!("{}", line);
        lines.push(String::from(line));
    }
    return lines;
}
