use std::fs::{File,read_to_string};
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;
use std::hash::Hash;
use std::fmt;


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

pub struct Counter<T>{
    map : HashMap<T,usize>,
}

impl<T : Clone + Eq + Hash + fmt::Display> Counter<T>{
    pub fn new(countable : &Vec<T>)->Self{
        let mut new_map : HashMap<T,usize> = HashMap::<T,usize>::new();
        
        for item in countable{
            match new_map.get(&item){
                Some(val) => new_map.insert(item.clone(), val+1),
                None => new_map.insert(item.clone(), 1)
            };
        }
        return Counter{
            map : new_map
        }
    }
    
    pub fn print(&self){
        println!("\nprinting counter... ");
        for (key,val) in self.map.iter() {
            println!("key ({}) : val({})",key,val);
        }
        println!();
    }
    
    pub fn all_unique(&self)->bool{
        for val in self.map.values() {
            if *val > 1usize {
                return false;
            }
        }
        return true;
    }
}




