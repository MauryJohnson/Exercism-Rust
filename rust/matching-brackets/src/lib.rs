use std::collections::HashMap;

//{[)][]}"
// ((()))
// ({)} - fails 
// ({})
// recursive check should return the index of the bracket when successful 
// If index is <0 or index is overlapping with index of Different Bracket type, return false 
//
//A map will store current state of visited 
//This map is shared dwonstream recursively, and also shared upstream to parent brackets 
//This will ensure that we don't duplicate our searches
//If hashmap length is positive, at end result, then we have correctly brackets
//[(])
//
fn recursive_check<'a>(string: &str,index:usize, find: (usize,char),map:&'a mut HashMap<usize,usize>) -> &'a HashMap<usize,usize> {

    if string.is_empty() {
        return map;
    }

    //map stores ALL bracket states
    //If bracket state is completed, hashmap will then set that bracket domain
    for (j,c) in string.chars().enumerate() {
        
        let i = index+j;

        if map.get(&i).is_none() {

	        if c=='(' || c=='[' || c=='{' {
	
	            map.insert(i,i);
		
	            recursive_check(&string[j+1..string.len()],i+1,(i,c),map); //{

	        }
	        else if c==')' && find.1 =='(' || c==']' && find.1 =='[' || c=='}' && find.1 =='{' {
                    let k = map.entry(find.0).or_insert(find.0);
	            *k=i;

                    map.insert(i,find.0);
	            break;
	        }
	        else if c==')' || c==']' || c=='}' {
                    map.insert(i,i);
	        }
      
        }
    }

    map
}

pub fn brackets_are_balanced(string: &str) -> bool {
    
    let mut m = HashMap::new();

    recursive_check(string,0,(0,' '),&mut m);

    for (i,j) in m.iter() {
        if i==j {
            return false;
        }
    }
    
    m.len()%2==0
}
