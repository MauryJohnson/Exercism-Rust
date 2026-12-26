pub fn nth(n: u32) -> u32 {
    let mut prime_count = 0;
    for next_prime in 2.. {
        let mut is_prime = true;
        for k in 2..next_prime {
            if next_prime % k ==0 {
                is_prime = false;
                break;
            }
        }
        if is_prime {
            if prime_count == n {
                return next_prime;
            }
            prime_count+=1;
        }
    }
    2
}
