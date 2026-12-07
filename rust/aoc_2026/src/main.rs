#[allow(dead_code,nonstandard_style,unused)]
mod utils;
mod exercises;

#[allow(dead_code,nonstandard_style,unused)]
fn main() {
    // let address : &str = "./src/sample.txt";
    let address : &str = "./src/data.txt";
    
    let mut lines : Vec<String> = utils::address_to_string(address);
    
    // exercises::ex1::solution_part1(lines);
    exercises::ex2::solution_part2(lines);
}
