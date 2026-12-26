use std::collections::BTreeMap;

pub fn transform(h: &BTreeMap<i32, Vec<char>>) -> BTreeMap<char, i32> {
    h.iter().fold(BTreeMap::new(),|mut acc,(&x,y)| {

        y.iter().for_each(|&c| {

            acc.insert(c.to_lowercase().nth(0).expect("failed"),x);

        });

        acc
    
    })
}
