use std::collections::HashSet;

pub fn solution_part1(lines : Vec<String>, print_flag : bool){
    let Data : String = lines[0].to_string().to_owned();

    let mut instruction_set : InstructionSet = InstructionSet::new(false);
    
    instruction_set.extract_instructions(Data);
    
    let k : usize = 3;
    instruction_set.find_all_k_subsequences(k);
    
    instruction_set.get_reachable_nums();
    
    instruction_set.print_reachable_nums();
    
    instruction_set.sum_reachable_nums();
}

pub fn solution_part2(lines : Vec<String>, print_flag : bool){
    let Data : String = lines[0].to_string().to_owned();

    let mut instruction_set : InstructionSet = InstructionSet::new(false);
    
    instruction_set.extract_instructions(Data);
    
    instruction_set.find_all_subsequences();
    
    instruction_set.sum_reachable_nums();
}

struct InstructionSet {

    number : String,
    list : Vec<String>,
    executables : Vec<Vec<String>>,
    print_flag : bool,
    reachable_nums : HashSet<usize>
    
}

impl InstructionSet {

    fn new(Print_flag : bool)->Self {
    
        return InstructionSet {
            number : "0".to_string(),
            list : vec![],
            executables : vec![],
            reachable_nums : HashSet::<usize>::from([0]),
            print_flag : Print_flag,
        }
        
    }
    
    fn sum_reachable_nums(&mut self)->usize{
        let total : usize = self.reachable_nums.iter().sum();
        println!("sum of reachable numbers : {}",total);
        return total;
    }
    
    fn print_reachable_nums(&mut self){
        println!("\nfound {} reachable numbers :",self.reachable_nums.len());
        for key in self.reachable_nums.iter() {
            println!("{}",key);
        }
    }
    
    fn get_reachable_nums(&mut self) {
        let L : usize = self.executables.len();
        
        for i in 0..L {
            let reachable_number : usize = self.run_next_executable();
            self.reachable_nums.insert(reachable_number);
            self.reset();
        }
    }
    
    fn extract_instructions(&mut self, data: String) {
        self.list = data.split(' ').map(String::from).collect();
    }
    
    fn run_next_executable(&mut self)->usize{
        let executable : Vec<String> = self.executables.pop().unwrap();
        
        for instruction in executable {
            if self.print_flag {
                println!("{:?}",instruction);
                println!("result : {}\n",self.number);
            }
            self.press_button(instruction);
        }
        return self.get_num();
    }
    
    fn get_num(&mut self)->usize{
        return self.number.parse::<usize>().unwrap();
    }
    
    fn reset(&mut self){
        self.number = "0".to_string();
    }
    
    fn press_button(&mut self, instruction : String){
        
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
    
    fn find_all_subsequences(&mut self){
        let mut found_all : bool = false ; 
        let mut count : usize = 0 ; 
        
        while !found_all {
        // while !found_all && count < 6 {
            found_all = true;
            let mut reachable_nums_copy : HashSet<usize> = self.reachable_nums.clone();
            let mut new_reachable_nums : Vec<usize> = vec![];
            
            
            for key in reachable_nums_copy.into_iter() {
                let mut list : Vec<String> = self.list.clone();
                
                for button in list.into_iter() {
                    self.number = key.to_string();
                    self.press_button(button);
                    new_reachable_nums.push(self.get_num());
                }
            }
            for num in new_reachable_nums.into_iter(){
                if num > 9999 {continue}
                match self.reachable_nums.get(&num){
                    Some(_) => (),
                    None => {
                        self.reachable_nums.insert(num);
                        found_all = false ;
                    }
                }
            }
            // self.print_reachable_nums();
            count +=1;
        }
    }
    
    fn find_all_k_subsequences(&mut self, k : usize){
        let mut current : Vec<String> = vec![];
        self.find_all_k_subsequences_recurse(current,self.list.clone(),k);
    }
    
    fn find_all_k_subsequences_recurse(&mut self,current : Vec<String> ,instructions : Vec<String>, k : usize){
        if current.len() >= k {
            // println!("{:?}",current);
            self.executables.push(current);
            return 
        }
        let L : usize = instructions.len();
        
        for idx in 0..L  {
            let mut reduced_instructions : Vec<String> = instructions.clone();
            let added_item : String = reduced_instructions[idx].clone();
            let mut extended_current : Vec<String> = current.clone();
            extended_current.push(added_item);
            self.find_all_k_subsequences_recurse(extended_current,reduced_instructions,k);
        }
    }
}
