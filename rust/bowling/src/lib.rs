#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NotEnoughPinsLeft,
    BonusRound,
    GameComplete,
    GameStart
}

pub struct BowlingGame {
    score:u16,
    state:Error,
    bonus_state:u16,
    //A Normal roll is X,0,0
    //A Strike is 10,X,Y
    //A Spare is X,Y+X=10,Z
    //Each variable for spare and strike must be filled in with value of the next rolls 
    //Initial value is -1 for all 
    rolls:Vec<(u16,u16,u16,u16)>
}

#[derive(Debug, PartialEq, Eq)]
enum Type {
    Spare,
    Strike,
    Open
}

impl BowlingGame {
    pub fn new() -> Self {
        BowlingGame {
            score:0, 

            bonus_state:0,
            //(rolls,pins,turn1,turn2)
            rolls:Vec::<(u16,u16,u16,u16)>::from([(2,10,11,11)]),
            state:Error::GameStart,
        }
    }

    fn get_type(&mut self,round:usize)->Type{

        match self.rolls.get(round) {
            Some(roll)=>{
                if roll.0==1 && roll.1==0 {
                    Type::Strike
                }
                else if roll.0==0 && roll.1==0 {
                    Type::Spare
                }
                else {
                    Type::Open
                }

            },
            _=>Type::Open
        }

    }

    //IF round is <10, If we have previous strike within our roll count, we must update previous strike data with current roll
    //
    fn roll_prev(&mut self, pins: u16) {
        let length = self.rolls.len()-1;
        if length+1>=2 {
            
            //let prevRoll = self.rolls.get(l-1).unwrap();
            //let current_roll = self.rolls.get(l).unwrap().0; 
            //This is a strike 
 
            let t2 = match length+1 {
                3.. =>[length-2,length-1],
                _=>[length-1,usize::MAX]
            };

            for l in t2.iter() {
                    
                    let t:Type = self.get_type(*l); 
	            
                    if (t==Type::Spare || t==Type::Strike) 
                        && let Some(current_roll) = self.rolls.get(length){ 
	                        if current_roll.0<=1 && self.rolls.get(*l).unwrap().2==11 {
		                    //prevRoll.2=pins;
                                    self.rolls.get_mut(*l).unwrap().2=pins;
		                    self.score+=pins;
		                }
		                else if t==Type::Strike && self.rolls.get(*l).unwrap().3==11 {
		                    //prevRoll.3=pins;
		                    self.rolls.get_mut(*l).unwrap().3=pins;
                                    self.score+=pins;
		                }
	                }
            }
        }
    }

    pub fn roll(&mut self, pins: u16) -> Result<(), Error> {
        if self.state == Error::GameComplete {
            return Err(Error::GameComplete)
        }
        
        //todo!("Record that {pins} pins have been scored");
        let mut l = self.rolls.len()-1;
        let pins_left = &mut self.rolls.get_mut(l).unwrap();
        
        if pins > pins_left.1 || pins > 10 { 
            return Err(Error::NotEnoughPinsLeft)
        }

        match pins_left.1 - pins {
            0.. =>{
                pins_left.0-=1;
                pins_left.1-=pins;
                self.score+=pins;  

                let mut strike = pins_left.0==1 && pins_left.1==0;
                let mut spare = pins_left.0==0 && pins_left.1==0;
              
                if self.state==Error::BonusRound {
                    self.bonus_state+=1;
                    //If I Strike on first turn, I get 2 more turns 
                    //If I Strike on second turn, I get 1 more turn 
                    //If I Spare on second turn, I get 1 more turn 
                    //If I Open on any turn, I get 0 more turns
                    //All Scores are added
                    //if pins_left.1==0 && pins_left.0==1 {
                    if strike
                        && self.bonus_state<=2 {
                            pins_left.0=2;
                            pins_left.1=10;
                    }

                    if spare 
                        && self.bonus_state==2 {
                            pins_left.0+=1;
                            pins_left.1=10;
                        }    

                }
                
                let rolled_all=pins_left.0==0;
                strike = pins_left.0==1 && pins_left.1==0;
                spare = pins_left.0==0 && pins_left.1==0;
                let strike_or_spare = strike || spare;
                let done = rolled_all || strike_or_spare;

                if self.state!=Error::BonusRound || (self.state==Error::BonusRound && self.bonus_state<=2) {
                    self.roll_prev(pins);
                }
                
                if done {
                    
                    l = self.rolls.len();

                    let t = self.get_type(l-1);
                    
                    if l==10 {
                        
                        if (t==Type::Strike || t==Type::Spare) && self.state!=Error::BonusRound {

                            self.state = Error::BonusRound;
                            
                            if t == Type::Strike {
                                self.bonus_state = 1;
                                self.rolls.get_mut(l-1).unwrap().0=2;
                                self.rolls.get_mut(l-1).unwrap().1=10;
                            }
                            else {
                                self.bonus_state = 2;
                                self.rolls.get_mut(l-1).unwrap().0=1;
                                self.rolls.get_mut(l-1).unwrap().1=10;
                            }

                        }
                        else {
                            self.state = Error::GameComplete;         
                        }
                    }
	            //else if l>=12 && rolledTwice {
                      //      self.state = Error::GameComplete;
                    //}

                    if self.state!=Error::BonusRound && self.state!=Error::GameComplete {

	                    self.rolls.push(
	                        (2,10,11,11)
	                    );
                
                    }
                }
     
                Ok(())
            }
        }
    }

    pub fn score(&self) -> Option<u16> {
        //todo!("Return the score if the game is complete, or None if not.");
        match self.state {
            Error::GameComplete=>Some(self.score),
            _=>None
        }
    }
}
