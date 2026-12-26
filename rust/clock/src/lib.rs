use std::fmt;
use fmt::Formatter;
use std::fmt::Error;
use std::fmt::Display;

pub struct Clock {
    hours:i32,
    minutes:i32
}

impl Clock {
    pub fn new(mut hours: i32, mut minutes: i32) -> Self {

        while minutes>59 {
            minutes-=60;
            hours+=1;
        }

        while minutes<0 {
            minutes+=60;
            hours-=1;
        } 

        while hours>24 {
            hours-=24;
        }

        while hours<0 {
            hours+=24;
        }
        
        Self {hours, minutes}
    }

    pub fn add_minutes(&self, minutes: i32) -> Self {
        
        let s:Clock = Clock::new(self.hours,self.minutes+minutes);

        s
    }

}

impl fmt::Debug for Clock {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        f.debug_struct("Clock")
         .field("hours", &self.hours)
         .field("minutes", &self.minutes)
         .finish()
    }
}

impl PartialEq for Clock {
    fn eq(&self,other:&Clock) -> bool {
        self.hours%24==other.hours%24 && other.minutes==self.minutes
    }
}

impl Display for Clock {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        
        let format_hours:String = if self.hours == 24 {
           "00".to_string()
        }
        else if self.hours < 10 {
           format!("0{}",self.hours)
        }
        else{
            format!("{}",self.hours)
        };

        let format_minutes:String =  if self.minutes < 10 {
            format!("0{}",self.minutes)
        }
        else{
            format!("{}",self.minutes)
        };
        
        write!(f,"{}:{}",format_hours,format_minutes)
    }
}
