#[derive(Debug)]
pub struct Duration {
    seconds:u64
}

impl From<u64> for Duration {
    fn from(s: u64) -> Self {
        Duration {
            seconds:s
        }
    }
}

pub trait Planet {
    
    const YEARS_COEFFICIENT:f64 = 1.0;

    fn years_during(d: &Duration) -> f64 {
        ((d.seconds as f64)/60.0/60.0/24.0/(365.25)) / Self::YEARS_COEFFICIENT
    }
}

pub struct Mercury;
pub struct Venus;
pub struct Earth;
pub struct Mars;
pub struct Jupiter;
pub struct Saturn;
pub struct Uranus;
pub struct Neptune;

impl Planet for Mercury{
    const YEARS_COEFFICIENT:f64 = 0.2408467;
}
impl Planet for Venus{
    const YEARS_COEFFICIENT:f64 = 0.61519726;
}
impl Planet for Earth{
}
impl Planet for Mars{
    const YEARS_COEFFICIENT:f64 = 1.8808158;
}
impl Planet for Jupiter{
    const YEARS_COEFFICIENT:f64 = 11.862615;
}
impl Planet for Saturn{
    const YEARS_COEFFICIENT:f64 = 29.447498;
}
impl Planet for Uranus{
    const YEARS_COEFFICIENT:f64 = 84.016846;
}
impl Planet for Neptune{
    const YEARS_COEFFICIENT:f64 = 164.79132;
}