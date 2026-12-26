
fn isPrime(prime:u64) -> bool {

    if prime==2 {
        return true;
    }

    for i in 2..=prime.isqrt() {

        if prime % i ==0{
            return false;
        }

    }

    true
}

fn nextPrime(mut prevPrime:u64) -> u64 {

    prevPrime+=1;

    return loop {
        
       if isPrime(prevPrime) {
            break prevPrime
       }
 
       else{
            prevPrime+=1;
       }

    }

}

pub fn factors(mut n: u64) -> Vec<u64> {
    let mut primeFactors:Vec<u64> = Vec::new();
    let mut primeNumber:u64 = 2;       
    let mut divider:u64 = 1;
    
    loop {

        if n/divider<=1 || primeNumber > n/divider{
            break;
        }

        if (n / divider)%primeNumber == 0 {
            primeFactors.push(primeNumber);
            if divider == 1 {
                divider = primeNumber;
            }
            else{
                divider = divider * primeNumber;
            }
        }
        else{
            primeNumber = nextPrime(primeNumber);
        }

    }

    primeFactors
}
