
pub fn solution_part1(lines : Vec<String>, print_flag : bool){
    let line : &String = &lines[0];
    extract_instructions(line);
}

fn extract_instructions(data : &str){
    let Data : String = data.to_string();
    let instructions : Vec<&str> = Data.split(' ').collect();
    for instruction in instructions {
        println!("{:?}",instruction);
        
        let c_s : Vec<char> = instruction.chars().collect();
        if c_s[1] == '*' {
            
        }
    }
}

// [A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
fn Append_digit(result : String, digit : &str)->String{
   return result + digit;
}
// [*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
fn Mult_by_digit(result : String, digit : &str)->String{
    let numeric_result : usize = result.parse::<usize>().unwrap();
    let numeric_digit : usize = digit.parse::<usize>().unwrap();
    
    return (numeric_result * numeric_digit).to_string();
}
// [/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
fn Divide_by_digit(result : String, digit : &str)->String{
    let numeric_result : usize = result.parse::<usize>().unwrap();
    let numeric_digit : usize = digit.parse::<usize>().unwrap();
    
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
    return result.to_string();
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
        return result[0..result.len()-2].to_string();
    }
}
