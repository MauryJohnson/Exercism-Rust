#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInputBase,
    InvalidOutputBase,
    InvalidDigit(u32),
}

pub fn convert (number: &[u32], from_base: u32, to_base: u32) -> Result<Vec<u32>, Error> {
        if from_base <=1 {
            return Err(Error::InvalidInputBase)
        }
        if to_base <=1 {
            return Err(Error::InvalidOutputBase)
        }

        let mut invalid_digit:u32 = 0;

        let mut total_value = number.iter().rev().enumerate().fold(0_u32,|mut acc,(i,&x)|{
            acc+= (from_base).pow(i as u32) * x;
            if x >= from_base {
                invalid_digit = x;
            }
            acc
        });

        if invalid_digit !=0 {
           return Err(Error::InvalidDigit(invalid_digit))
        }

        if total_value ==0 {
            return Ok(vec![0])
        }
        
        let mut bits:Vec<u32> = Vec::new();

        let max_bits:u32 = total_value.ilog(to_base)+1;

        for i in (0..=max_bits).rev() {
            
            for j in (0..to_base).rev() {
                let v = to_base.pow(i) * j;
                if v <= total_value {
                    total_value-=v;
                    if j==0 && bits.is_empty() {
                        break;
                    }
                    bits.push(j);
                    break;
                }
            }
        }

        Ok(bits)
}
