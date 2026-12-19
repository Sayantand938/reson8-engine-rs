
use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

pub fn gcd(mut a: i128, mut b: i128) -> i128 { while b != 0 { let t = a % b; a = b; b = t; } a.abs() }

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Fraction { pub num: i128, pub den: i128 } // den > 0, normalized

impl Fraction {
    pub fn new(num: i128, den: i128) -> Fraction {
        assert!(den != 0);
        if num == 0 { return Fraction{num:0, den:1}; }
        let g = gcd(num, den); let mut n = num/g; let mut d = den/g;
        if d < 0 { n = -n; d = -d; }
        Fraction{num:n, den:d}
    }
    pub fn int(n: i128) -> Fraction { Fraction{num:n, den:1} }
    pub fn zero() -> Fraction { Fraction{num:0, den:1} }
    pub fn one() -> Fraction { Fraction{num:1, den:1} }
    pub fn is_zero(&self) -> bool { self.num==0 }
    pub fn to_f64(&self) -> f64 { self.num as f64 / self.den as f64 }
    // Python Fraction(str): accepts "1.5", "3/2", " 3 ", "+3", "1e2" roughly; also "1.4" decimal.
    pub fn parse(s: &str) -> Option<Fraction> {
        let s = s.trim();
        if s.is_empty() { return None; }
        if let Some((a,b)) = s.split_once('/') {
            let a: i128 = a.trim().parse().ok()?; let b: i128 = b.trim().parse().ok()?;
            if b==0 { return None; }
            return Some(Fraction::new(a,b));
        }
        // decimal / exponent via manual
        let (neg, s2) = if let Some(x)=s.strip_prefix('-') { (true,x) } else if let Some(x)=s.strip_prefix('+') { (false,x) } else { (false,s) };
        let (mant, exp): (&str, i32) = match s2.split_once(['e','E']) {
            Some((m,e)) => (m, e.parse().ok()?),
            None => (s2, 0),
        };
        let (intp, fracp) = match mant.split_once('.') { Some((a,b)) => (a,b), None => (mant,"") };
        if intp.is_empty() && fracp.is_empty() { return None; }
        if !intp.chars().all(|c|c.is_ascii_digit()) || !fracp.chars().all(|c|c.is_ascii_digit()) { return None; }
        let digits = format!("{}{}", if intp.is_empty(){"0"}else{intp}, fracp);
        let mut num: i128 = digits.parse().ok()?;
        let mut den: i128 = 10i128.pow(fracp.len() as u32);
        if exp > 0 { num *= 10i128.pow(exp as u32); } else if exp < 0 { den *= 10i128.pow((-exp) as u32); }
        if neg { num = -num; }
        Some(Fraction::new(num, den))
    }
    pub fn floor_div(&self, other: Fraction) -> i128 {
        // floor(self/other)
        let q = Fraction::new(self.num*other.den, self.den*other.num);
        let mut f = q.num.div_euclid(q.den); f
    }
    pub fn round_half_even(&self) -> i128 {
        let q = self.num.div_euclid(self.den); let r = self.num.rem_euclid(self.den);
        let twice = 2*r;
        if twice < self.den { q } else if twice > self.den { q+1 } else if q % 2 == 0 { q } else { q+1 }
    }
    pub fn abs(&self) -> Fraction { Fraction::new(self.num.abs(), self.den) }
}
impl Default for Fraction { fn default() -> Self { Fraction::zero() } }
impl fmt::Display for Fraction {
    fn fmt(&self, f:&mut fmt::Formatter) -> fmt::Result {
        if self.den==1 { write!(f,"{}",self.num) } else { write!(f,"{}/{}",self.num,self.den) }
    }
}
impl Add for Fraction { type Output=Fraction; fn add(self,o:Fraction)->Fraction{ Fraction::new(self.num*o.den+o.num*self.den, self.den*o.den)} }
impl Sub for Fraction { type Output=Fraction; fn sub(self,o:Fraction)->Fraction{ Fraction::new(self.num*o.den-o.num*self.den, self.den*o.den)} }
impl Mul for Fraction { type Output=Fraction; fn mul(self,o:Fraction)->Fraction{ Fraction::new(self.num*o.num, self.den*o.den)} }
impl Div for Fraction { type Output=Fraction; fn div(self,o:Fraction)->Fraction{ Fraction::new(self.num*o.den, self.den*o.num)} }
impl Neg for Fraction { type Output=Fraction; fn neg(self)->Fraction{ Fraction{num:-self.num, den:self.den}} }
impl PartialOrd for Fraction { fn partial_cmp(&self,o:&Fraction)->Option<Ordering>{ Some(self.cmp(o)) } }
impl Ord for Fraction { fn cmp(&self,o:&Fraction)->Ordering{ (self.num*o.den).cmp(&(o.num*self.den)) } }

impl std::ops::AddAssign for Fraction{ fn add_assign(&mut self,o:Fraction){ *self=*self+o; } }
impl std::ops::MulAssign for Fraction{ fn mul_assign(&mut self,o:Fraction){ *self=*self*o; } }
impl std::iter::Sum<Fraction> for Fraction{ fn sum<I:Iterator<Item=Fraction>>(iter:I)->Self{ iter.fold(Fraction::zero(),|a,b|a+b) } }
impl<'a> std::iter::Sum<&'a Fraction> for Fraction{ fn sum<I:Iterator<Item=&'a Fraction>>(iter:I)->Self{ iter.fold(Fraction::zero(),|a,b|a+*b) } }
impl std::ops::SubAssign for Fraction{ fn sub_assign(&mut self,o:Fraction){ *self=*self-o; } }
pub fn round_half_even_f64(x: f64) -> f64 {
    // Python round(): bankers rounding
    let f = x.floor(); let diff = x - f;
    if diff < 0.5 { f } else if diff > 0.5 { f+1.0 } else if (f as i128) % 2 == 0 { f } else { f+1.0 }
}
pub fn frac_from_f64_str(s:&str)->Option<Fraction>{ Fraction::parse(s) }
