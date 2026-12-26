

fn binary_search< T >(array: &[T],even:bool, index:usize, key:T) -> Option<usize>

where T: std::cmp::PartialEq + std::cmp::PartialOrd

{

    let l:usize = array.len();
    
    if l==0 {
        return None;
    }

    let middle:usize = l/2;

    let middle_value:&T = &array[middle];
    
    if *middle_value == key {
        if even {
            Some(index+1)
        }
        else{
            Some(index)
        }
    }

    else if key < *middle_value && middle>0 {
        let next_array = &array[0..=middle-1];
        binary_search(next_array,even,index-(next_array.len()/2+1),key)
    }
    else if key > *middle_value && middle<l-1 {
        let next_array = &array[middle+1..=l-1];
        binary_search(next_array,even,index+next_array.len()/2+1,key)
    }
    else{
        None
    }
}
// compare key to item within middle of array 
// if key == middle, return its index 
// if key < middle, return left section -> 0,index-1 
// if key > middle, return right section -> index+1,length
pub fn find<T,S>(array: S, key: T) -> Option<usize> 

where T:std::cmp::PartialOrd + std::cmp::PartialEq,
      S:AsRef<[T]> 
{
    let s = array.as_ref();
    let l = s.len();
    binary_search(array.as_ref(),l%2==0,(s.len())/2,key) 
}
