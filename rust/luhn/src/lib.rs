pub fn is_valid(code: &str) -> bool {

    if code.bytes().filter(|x| (*x as char)!=' ').count()<=1 
       || 
       code.bytes().filter(|x| !(*x as char).is_ascii_digit()&& *x!=b' ').count()>0 {
        return false;
    }

    let sum1 = code.bytes().rev().skip(1).filter(|x| (*x as char)!=' ').step_by(2).map(|x| {
        let y = (x as char).to_digit(10).unwrap_or(0);
        
        if y*2 > 9 {
            y*2 - 9
        }
        else {
            y*2
        }
        
    }).sum::<u32>();

    let sum2 = code.bytes().rev().filter(|x| (*x as char)!=' ').map(|x| (x as char).to_digit(10).unwrap_or(0)).step_by(2).sum::<u32>();

    ((10 - ((sum1+sum2) % 10)) % 10) %10==0
}