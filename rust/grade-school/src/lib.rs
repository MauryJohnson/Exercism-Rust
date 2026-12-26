use std::cmp::Ordering;

pub struct School {
    Students:Vec<(String,u32)>
}

fn compareStudents(a:&(String,u32),b:&(String,u32)) -> Ordering {

    if let cmp = a.0.cmp(&b.0) {
      return cmp; 
    }

    return Ordering::Equal;
}

fn compareGrades (a:&(String,u32),b:&(String,u32)) -> Ordering {
	
        let studentComparison = compareStudents(a,b);

        if a.1 != b.1 {
	    
            if a.1 < b.1 {
                return Ordering::Less;
            }
            else if a.1 > b.1{
                return Ordering::Greater;
            }
            else{
                return Ordering::Equal;
            }

	
	}
	else{

            return studentComparison;

	}

}

impl School {
    pub fn new() -> School {
        School {
            Students:Vec::new()
        }
    }

    pub fn add(&mut self, grade: u32, student: &str) {
        //todo!("Add {student} to the roster for {grade}")
        let new_student = (student.to_string(),grade);

        if let None = self.Students.iter().find(|&student| *student.0==new_student.0) {
            self.Students.push((student.to_string(),grade));
        }

    }

    pub fn grades(&self) -> Vec<u32> {
        //todo!()
        
        let mut students_sorted:Vec<_> = self.Students.iter().collect();
        
        students_sorted.sort_by(|a,b| compareGrades(a,b));

        students_sorted.iter().fold(Vec::new(),|mut acc:Vec<u32>,v:&&(String,u32)| {
      
            if let None = acc.iter().find(|&grade| *grade == v.1) {
                acc.push(v.1);
            }

            acc

        })
    }

    // If `grade` returned a reference, `School` would be forced to keep a `Vec<String>`
    // internally to lend out. By returning an owned vector of owned `String`s instead,
    // the internal structure can be completely arbitrary. The tradeoff is that some data
    // must be copied each time `grade` is called.
    pub fn grade(&self, grade: u32) -> Vec<String> {
        //todo!("Return the list of students in {grade}")
         let students_sorted:Vec<_> = self.Students.iter().collect();
         let mut students_sorted_filtered = students_sorted.iter().filter(|a| a.1==grade).collect::<Vec<_>>();

         students_sorted_filtered.sort_by( |a,b| compareGrades(a,b) );

         let result = students_sorted_filtered.iter().fold(Vec::new(),|mut acc,v| {
       
            acc.push(v.0.clone());

            acc

        });

         result
    }
}
