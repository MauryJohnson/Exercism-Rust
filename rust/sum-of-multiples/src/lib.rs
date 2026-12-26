use std::collections::HashMap;

pub fn sum_of_multiples(limit: u32, factors: &[u32]) -> u32 {
    
    let mut mapOfCommonDenominators:HashMap<u32,u32> = HashMap::new();
    
    println!("{},{:?}",limit,factors);

    //Create map that stores all unique factors into an array
    factors.iter().fold(0,|acc:u32,x:&u32| -> u32 {
        
        if *x==0 {
            return acc+0
        }

        let commonDenominators = (1..=(limit / *x)).into_iter().map(|y:u32| ->u32 {
          
            let denominator:u32 =  (*x) * (y);

            if denominator<limit && mapOfCommonDenominators.get(&denominator).is_none() {
                mapOfCommonDenominators.insert(denominator,denominator);
                denominator
            }
            else{
                0
            }

        }).fold(0,|acc2,y| acc2+y);

        println!("data {}",commonDenominators);
        acc + commonDenominators
    })
}
