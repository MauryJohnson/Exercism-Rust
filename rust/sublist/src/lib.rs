#[derive(Debug, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    Sublist,
    Superlist,
    Unequal,
}

fn get_denominator(number:i32) -> String {
    number.to_string().chars().fold(String::new(),|acc,_unused| acc+"_")
}

fn list_to_string(list: &[i32]) -> String {
    list.iter().fold(String::new(),|acc,x|  acc + &get_denominator(*x) + &x.to_string().chars().fold(String::new(),|acc,x| acc+&get_denominator(x as i32)+&x.to_string()))
}

pub fn sublist(first_list: &[i32], second_list: &[i32]) -> Comparison {
    
    let first_list_string = list_to_string(first_list);

    let second_list_string = list_to_string(second_list);
    
    if first_list_string == second_list_string {
        return Comparison::Equal
    }
    else if second_list_string.contains(&first_list_string) {
        return Comparison::Sublist
    }
    else if first_list_string.contains(&second_list_string) {
        return Comparison::Superlist
    }

    Comparison::Unequal
}
