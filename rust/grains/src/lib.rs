pub fn square(s: u64) -> u64 {
    2_u64.pow((s-1_u64).try_into().unwrap())
}

pub fn total() -> u64 {
    
    (1_u64..=64_u64).map(|x| square(x)).sum::<u64>()
        
}
