use std::collections::HashSet;

pub fn solution_part1(lines : Vec<String>, print_flag : bool){
    let Data : &str = &lines[0].to_string();
    let mut instruction_set : InstructionSet = InstructionSet::new(print_flag);
    
    // instruction_set.extract_instructions(Data);
    
    println!("num of instructions : {}\n",instruction_set.list.len());
    let k : usize = 3;
    let results : Vec<Vec<&str>> = instruction_set.find_all_subsequences(k);
    println!("\nnum of possible subsequences of size {} : {}",k,results.len());
    
    let lines : Vec<String> = results.into_iter().map(|x| x.join(" ")).collect();
    // for line in lines {
    //     println!("{:?}",line);
    // }
    
    instruction_set.get_reachable_nums(lines);
}

pub fn solution_part2(lines : Vec<String>, print_flag : bool){

}

struct InstructionSet <'a>{

    number : String,
    list : Vec<&'a str>,
    print_flag : bool,
    reachable_nums : HashSet<usize>
    
}

impl<'a> InstructionSet <'a> {
    fn new(Print_flag : bool)->Self {
        return InstructionSet {
            number : "0".to_string(),
            list : vec![],
            reachable_nums : HashSet::<usize>::new(),
            print_flag : Print_flag,
        }
    }
    
    fn print_reachable_nums(&mut self){
        println!("\nall reachable numbers :");
        for key in self.reachable_nums.iter() {
            println!("{}",key);
        }
    }
    
    fn get_reachable_nums(&mut self, instruction_lists : Vec<String>){
        let L : usize = instruction_lists.len();
        for i in 0..L {
            let list : & String = &'a instruction_lists[i];
            self.extract_instructions(list);
            self.apply_instruction_list();
            self.reachable_nums.insert(self.number.parse::<usize>().unwrap());
            if self.print_flag {
                println!("final output ({}) : {}\n",i,self.number);
            }
        }
    }
    
    fn apply_instruction_list(&mut self){
        if self.print_flag{
            println!("{}","-".repeat(20));
        }
        
        for instruction in self.list.clone() {
            if self.print_flag {
                println!("{:?}",instruction);
            }
            
            self.interpret_instruction(instruction);
            
            if self.print_flag {
                println!("result : {}\n",self.number);
            }
        }
    }
    
    fn extract_instructions(&mut self, data : &'a str){
        // let Data : String = data.clone().to_string();
        let instructions : Vec<&'a str> = data.split(' ').collect();
        self.list = instructions;
    }
    
    fn interpret_instruction(&mut self, instruction : &'a str){
        
        let c_s : Vec<char> = instruction.chars().collect();
        
        if c_s[1] == '*' {
            let digit : char = c_s[2];
            self.Mult_by_digit(digit);
            
           if self.print_flag{
                println!("multiplying by {}",c_s[2]);
           } 
           
        } else if c_s[1] == '/' {
            let digit : char = c_s[2];
            self.Divide_by_digit(digit);
            
            if self.print_flag{
                println!("dividing by {}",c_s[2]);
            }
            
        } else if c_s[2] == '-' {
        
            let first_digit : char = c_s[1];
            let second_digit : char = c_s[4];
            
            self.Replace_digit(first_digit,second_digit);
            
            if self.print_flag{
                println!("replacing {} with {}",c_s[1],c_s[4]);
            }
            
        } else if instruction.len() == 5 {
            self.Octal_representation();
            
            if self.print_flag{
                println!("representing octal form");
            }
            
        } else if instruction.len() == 6 {
            self.Backspace();
            
            if self.print_flag{
                println!("removing last digit");
            }
            
        } else {
            let digit : char = c_s[1];
            self.Append_digit(digit);
            
            if self.print_flag{
                println!("appending {}",c_s[1]);
            }
        }
        
        self.number = self.number.parse::<usize>().unwrap().to_string();
    }

    // [A]: When pressed, appends A to the displayed value. (If the displayed value was 0, it is replaced with A instead.) So, if the screen currently shows 0, pushing [3] once would change the value to 3, and pushing it a second time would change the value to 33.
    fn Append_digit(&mut self, digit : char){
        let digit_str : String = digit.to_string();
        self.number += &digit_str;
    }
    
    // [*A]: When pressed, multiplies the displayed value by A. If the screen currently shows 0, pushing [*11] once would leave the value as 0; if the screen currently shows 123, pushing [*11] would change the value to 1353.
    fn Mult_by_digit(&mut self, digit : char){
        let digit_str : String = digit.to_string();
        
        let numeric_result : usize = self.number.parse::<usize>().unwrap();
        let numeric_digit : usize = digit_str.parse::<usize>().unwrap();
        
        self.number = (numeric_result * numeric_digit).to_string();
    }
    
    // [/A]: When pressed, divides the displayed value by A, rounded down. If the screen currently shows 118, pushing [/7] would change the value to 16; pushing [/7] again would change the value to 2.
    fn Divide_by_digit(&mut self, digit : char){
        let digit_str : String = digit.to_string();
        
        let numeric_result : usize = self.number.parse::<usize>().unwrap();
        let numeric_digit : usize = digit_str.parse::<usize>().unwrap();
        
        self.number = (numeric_result / numeric_digit).to_string();
    }
    
    // [A->B]: When pressed, replaces all instances of A in the displayed value with B. If the screen currently shows 101, pushing [1->8] would change the value to 808. If the screen currently shows 0, pushing [0->8] would change the value to 8.
    fn Replace_digit(&mut self, first_digit : char, second_digit : char){
        let mut result_chars : Vec<char> = self.number.chars().collect();
        for i in 0..self.number.len() {
            if result_chars[i] == first_digit {
                result_chars[i] = second_digit;
            }
        }
        self.number = result_chars.into_iter().collect();
    }
    
    // [oct]: When pressed, replaces the displayed value with the digits of its octal representation. If the screen currently shows 123, pushing [oct] would change the value to 173; pushing [oct] a second time would change the value to 255.
    fn Octal_representation(&mut self){
        let numeric_result : usize = self.number.parse::<usize>().unwrap();
        let octal_result : String = format!("{:o}",numeric_result);
        self.number = octal_result.to_string();
    }
    
    // [bksp]: When pressed, removes the rightmost digit of the displayed value. (If the displayed value only had one digit, the value becomes 0 instead.) If the screen currently shows 26, pushing [bksp] would change the value to 2; pushing [bksp] a second time would change the value to 0, and pushing [bksp] again would leave the value as 0.
    fn Backspace(&mut self){
        if self.number.len() == 1 {
            self.number = "0".to_string()
        } else {
            self.number = self.number[0..self.number.len()-1].to_string();
        }
    }
    
    
    
    fn find_all_subsequences(&mut self, k : usize)->Vec<Vec<&str>>{
        let mut results : Vec<Vec<&str>> = vec![];
        let mut current : Vec<&str> = vec![];
        
        self.find_all_subsequences_recurse(current,self.list.clone(),&mut results,k);
        
        return results ;
    }
    
    fn find_all_subsequences_recurse(&mut self,current : Vec<&'a str> ,instructions : Vec<&'a str>,results :&mut Vec<Vec<&'a str>>, k : usize){
        if current.len() >= k {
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
            self.find_all_subsequences_recurse(extended_current,reduced_instructions,results,k);
        }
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
