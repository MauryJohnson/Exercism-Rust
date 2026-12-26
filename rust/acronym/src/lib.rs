pub fn abbreviate(phrase: &str) -> String {
    //Iterate chars of &str 
    //fold this str using a tuple which stores state info 
    //return resulting string.
    //First register is prev was alphabetic
    //Second register is prev was uppercase
    phrase.chars().fold((false,false,String::new()),|mut acc,c|{
        let is_alpha = c.is_alphabetic() || c=='\'';

        let is_upper = c.is_uppercase();
        
        if is_alpha && !acc.0 || is_upper && !acc.1 {
           acc.2+=&c.to_uppercase().to_string(); 
        }

        acc.0 = is_alpha;
        acc.1 = is_upper;

        acc
    }).2
}
