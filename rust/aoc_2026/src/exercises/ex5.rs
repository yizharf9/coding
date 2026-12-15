use std::collections::HashSet;

pub fn solution_part1(lines : Vec<String>, print_flag : bool){
    let Data : &str = &lines[0].to_string();
    let mut instructions : Vec<&str> = Data.split(' ').collect();
    println!("num of instructions : {}\n",instructions.len());
    
    let mut results : Vec<Vec<&str>> = vec![];
    let mut current : Vec<&str> = vec![];
    
    find_all_subsequences(current,instructions,&mut results);
    println!("\nnum of possible subsets : {}",results.len());
    
    let lines : Vec<String> = results.into_iter().map(|x| x.join(" ")).collect();
    
    sum_all_reachable_numbers(lines, print_flag);
}

fn find_all_subsequences<'a>(current : Vec<&'a str> ,instructions : Vec<&'a str>,results :&mut Vec<Vec<&'a str>>){
    if current.len() >= 3 {
        // println!("{:?}",current);
        results.push(current);
        return 
    }
    let L : usize = instructions.len();
    
    for idx in 0..L  {
        let mut reduced_instructions : Vec<&str> = instructions.clone();
        let added_item : &str = reduced_instructions[idx];
        let mut extended_current : Vec<&str> = current.clone();
        extended_current.push(added_item);
        find_all_subsequences(extended_current,reduced_instructions,results);
    }
}

fn sum_all_reachable_numbers(lines : Vec<String>, print_flag : bool){
    let L : usize = lines.len();
    // let mut numerical_results : Vec<usize> = vec![];
    let mut numerical_results : HashSet<usize> = HashSet::<usize>::new();
    
    for i in 0..L {
        let line : &String = &lines[i];
        let mut result : String = extract_instructions(line,print_flag);
        
        if print_flag {
            println!("final output ({}) : {}\n",i,result);
        }
        
        numerical_results.insert(result.parse::<usize>().unwrap());
    }
    
    if print_flag {
        println!("\nall reachable numbers :");
        for key in numerical_results.iter() {
            println!("{}",key);
        }
    }
    
    let total : usize = numerical_results.into_iter().sum();
    println!("sum of reachable numbers : {}\n",total);
}

fn extract_instructions(data : &str, print_flag : bool)->String{
    if print_flag{
        println!("{}","-".repeat(20));
    }
    let mut result : String = "0".to_string();
    let Data : String = data.to_string();
    let instructions : Vec<&str> = Data.split(' ').collect();
    
    for instruction in instructions {
        if print_flag {
            println!("{:?}",instruction);
        }
        
        let c_s : Vec<char> = instruction.chars().collect();
        
        if c_s[1] == '*' {
            let digit : char = c_s[2];
            result = Mult_by_digit(result, digit);
            
           if print_flag{
                println!("multiplying by {}",c_s[2]);
           } 
        } else if c_s[1] == '/' {
            let digit : char = c_s[2];
            result = Divide_by_digit(result, digit);
            
            if print_flag{
                println!("dividing by {}",c_s[2]);
            }
        } else if c_s[2] == '-' {
            let first_digit : char = c_s[1];
            let second_digit : char = c_s[4];
            result = Replace_digit(result, first_digit,second_digit);
            
            if print_flag{
                println!("replacing {} with {}",c_s[1],c_s[4]);
            }
            
        } else if instruction.len() == 5 {
            result = Octal_representation(result);
            
            if print_flag{
                println!("representing octal form");
            }
            
        } else if instruction.len() == 6 {
            result = Backspace(result);
            
            if print_flag{
                println!("removing last digit");
            }
            
        } else {
            let digit : char = c_s[1];
            result =  Append_digit(result, digit);
            
            if print_flag{
                println!("appending {}",c_s[1]);
            }
        }
        result = result.parse::<usize>().unwrap().to_string();
        if print_flag {
            println!("result : {}\n",result);
        }
    }
    return result;
}


// [A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
fn Append_digit(result : String, digit : char)->String{
    let digit_str : String = digit.to_string();
    return result + &digit_str;
}
// [*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
fn Mult_by_digit(result : String, digit : char)->String{
    let digit_str : String = digit.to_string();
    
    let numeric_result : usize = result.parse::<usize>().unwrap();
    let numeric_digit : usize = digit_str.parse::<usize>().unwrap();
    
    return (numeric_result * numeric_digit).to_string();
}
// [/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
fn Divide_by_digit(result : String, digit : char)->String{
    let digit_str : String = digit.to_string();
    
    let numeric_result : usize = result.parse::<usize>().unwrap();
    let numeric_digit : usize = digit_str.parse::<usize>().unwrap();
    
    return (numeric_result / numeric_digit).to_string();
}
// [A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
fn Replace_digit(result : String, first_digit : char, second_digit : char)->String{
    let mut result_chars : Vec<char> = result.chars().collect();
    for i in 0..result.len() {
        if result_chars[i] == first_digit {
            result_chars[i] = second_digit;
        }
    }
    return result_chars.into_iter().collect();
}
// [oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
fn Octal_representation(result : String)->String{
    let numeric_result : usize = result.parse::<usize>().unwrap();
    let octal_result : String = format!("{:o}",numeric_result);
    return octal_result.to_string();
}
// [bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change the value to 0, and pushing [bksp] again would leave the value as 0.
fn Backspace(result : String)->String{
    if result.len() == 1 {
        return "0".to_string()
    } else {
        return result[0..result.len()-1].to_string();
    }
}




fn find_all_ordered_subsets<'a>(instructions : Vec<&'a str>,results :&mut Vec<Vec<&'a str>>, idx : usize){
    // println!("index : {}, instructions {:?}",idx,instructions);
    
    if idx >= instructions.len() {
        // println!("index : {}, instructions {:?}",idx,instructions);
        return
    } else if instructions.len() == 3 {
        println!("index : {}, instructions : {:?}",idx,instructions);
        results.push(instructions);
        return 
    }
    
    let mut instructions_with_idx : Vec<&str> = instructions.clone();
    let mut instructions_without_idx : Vec<&str> = instructions.clone();
    instructions_without_idx.remove(idx);
    
    find_all_ordered_subsets(instructions_with_idx,results,idx+1);
    find_all_ordered_subsets(instructions_without_idx,results,idx);
}
