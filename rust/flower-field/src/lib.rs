fn count_flowers(garden:&[&str],row:i32,column:i32) ->usize {
    [
        (row-1,column-1),(row-1,column),(row-1,column+1),
        (row,column-1)/* Flower Goes Here! */,(row,column+1),
        (row+1,column-1),(row+1,column),(row+1,column+1),
    ]
    .iter()
    .filter(|(row,column)| {
        if *row<0 || *row >= garden.len() as i32 {
            return false;
        }
        if *column<0 || *column >= garden[*row as usize].len() as i32 {
            return false;
        }
        true
    })
    .map(|(row,column)| (*row as usize,*column as usize))
    .fold(0,|count,(row,column)| {
        if (garden[row].as_bytes()[column] as char) == '*' {
            count+1
        }
        else {
            count
        }
     })
}

pub fn annotate(garden: &[&str]) -> Vec<String> {
  
    let mut two_dimensional_array:Vec<String> = garden.iter().map(|x| String::from(*x)).collect::<Vec<_>>();

    for row in 0..garden.len() {
        for column in 0..garden[row].len() {
            if garden[row].as_bytes()[column] != b'*' {
                let count = count_flowers(garden,row as i32,column as i32);
              
                if count>0 {
                    two_dimensional_array.get_mut(row).expect("Should be a String").replace_range(column..=column,&count.to_string());
                }
            }
        }
    }

    two_dimensional_array
}