use std::collections::HashSet;
use std::collections::HashMap;

//patter
//tapper

//banana
//BANANA



pub fn anagrams_for<'a>(word: &str, possible_anagrams: &[&'a str]) -> HashSet<&'a str> {

    let mut hash_of_anagrams:HashSet<&'a str> = HashSet::new();
    
    let mut hash_of_chars:HashMap<char,u32> =  HashMap::new();
     
    for c in word.chars().map(|x| x.to_lowercase().next().unwrap()) {
        match hash_of_chars.get(&c) {
            Some(d) => {

                hash_of_chars.insert(c,d+1);
                
            },

            _=>{

                hash_of_chars.insert(c,1);

            }
        }
    }

    println!("{:?}",hash_of_chars);

    
    for word2 in possible_anagrams.iter() {
        
        let mut hash_of_chars2 = hash_of_chars.clone();
         
        if word2.len() > word.len() {
            continue;
        }

        if *(word2).to_lowercase() == word.to_lowercase() {
            continue;
        }

        for c in word2.chars() {
            
            let e = c.to_lowercase().next().unwrap();
            
            match hash_of_chars2.get(&e) {
                Some(d) => {

                    if *d<=1 {
                        hash_of_chars2.remove(&e);
                    }
                    else{
                        hash_of_chars2.insert(e,(*d)-1);
                    }

                },

                _ => {
                   
                    break;
                }
            }

        }

        
        if hash_of_chars2.len()==0 {
            hash_of_anagrams.insert(word2);
        }
    }

    hash_of_anagrams
}