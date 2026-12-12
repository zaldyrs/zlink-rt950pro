//! Bounded cycle-counter delay; caller supplies a verified upper clock bound.
//! A stalled counter returns an error instead of silently completing a delay.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{Clock,Duration,Timeout}
pub fn wait_ms(mut counter:impl FnMut()->u32,hz:u32,ms:u32,polls:u32)->Result<(),Error>{
    if !(1_000_000..=240_000_000).contains(&hz){return Err(Error::Clock);}
    let ticks=(u64::from(hz)*u64::from(ms)).div_ceil(1000);
    if ticks>u64::from(u32::MAX >> 1){return Err(Error::Duration);}
    if ticks==0{return Ok(());}
    let start=counter();
    for _ in 0..polls{
        if counter().wrapping_sub(start)>=ticks as u32{return Ok(());}
    }
    Err(Error::Timeout)
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn wrap_and_round_up(){
        let mut n=u32::MAX-500;
        assert_eq!(wait_ms(||{n=n.wrapping_add(1);n},1_000_001,1,1000),Err(Error::Timeout));
        assert_eq!(wait_ms(||{n=n.wrapping_add(1);n},1_000_001,1,1001),Ok(()));
    }
    #[test]fn invalid_and_stalled(){
        assert_eq!(wait_ms(||0,0,1,1),Err(Error::Clock));
        assert_eq!(wait_ms(||0,240_000_000,u32::MAX,1),Err(Error::Duration));
        assert_eq!(wait_ms(||0,8_000_000,20,100),Err(Error::Timeout));
        assert_eq!(wait_ms(||0,8_000_000,0,0),Ok(()));
    }
}
