//! Restricted RX transport encoding. No pin access, no generic TX writes.
//! Reference BK three-wire frame: address then 16 data bits, MSB first.
//! SI address is seven-bit 0x11. Actual timing/line ownership unresolved.
use crate::bk_rx::Chip;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{Forbidden,Identity,Ambiguous}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Align{First16,Last16}
pub fn bk_read_address(reg:u8)->Result<u8,Error>{
    if matches!(reg,0x00|0x10..=0x14|0x2a|0x2b|0x30|0x31|0x37|0x38|0x39|0x42|0x43|0x47|0x48|0x67){Ok(reg|0x80)}else{Err(Error::Forbidden)}
}
pub fn bk_rx_write_frame(reg:u8,value:u16)->Result<[u8;3],Error>{
    let allowed=match reg{
        0x30=>matches!(value,0|0x0200|0xbff1),
        0x37=>value==0x9f1f,
        0x38|0x39=>true,
        0x10=>value==0x0318,0x11=>value==0x033a,0x12=>value==0x03db,
        0x13=>value==0x03df,0x14=>value==0x0210,
        0x2a=>value==0x7400,0x2b=>value==0,0x42=>value==0x6b5a,
        0x43=>value==0x4008,0x47=>value==0x6042,
        // Do not permit arbitrary REG31 writes from an unverified inherited
        // state. A complete reviewed configuration is needed for that write.
        _=>false
    };
    if !allowed{return Err(Error::Forbidden);}
    let [hi,lo]=value.to_be_bytes();Ok([reg,hi,lo])
}
/// Restricted bench-only AF gain frame. Keep the reference gain1 and DAC
/// fields fixed; limit gain2 to the lowest ten settings (0..9).
/// Minimum gain is not silence. REG47 mute is a separate prerequisite.
pub fn bk_muted_gain_frame(percent:u8)->Result<[u8;3],Error>{
    if percent>20{return Err(Error::Forbidden);}
    let step=(u16::from(percent)*43+50)/100;
    let [hi,lo]=(0xb00f|(step<<4)).to_be_bytes();
    Ok([0x48,hi,lo])
}
pub fn decode_samples(samples:u32,align:Align)->Result<u16,Error>{
    if samples>0x1ffff{return Err(Error::Forbidden);}
    Ok(match align{Align::First16=>(samples>>1) as u16,Align::Last16=>samples as u16})
}
pub fn detect_id(samples:u32)->Result<Align,Error>{
    match (decode_samples(samples,Align::First16)?==0x4829,decode_samples(samples,Align::Last16)?==0x4829){
        (true,false)=>Ok(Align::First16),(false,true)=>Ok(Align::Last16),
        (true,true)=>Err(Error::Ambiguous),_=>Err(Error::Identity)
    }
}
/// Independent per-chip alignment; shared line does not imply identical timing.
#[derive(Default)]
pub struct Alignment{zero:Option<Align>,one:Option<Align>}
impl Alignment{
    pub fn record(&mut self,chip:Chip,samples:u32)->Result<(),Error>{
        let slot=match chip{Chip::Zero=>&mut self.zero,Chip::One=>&mut self.one};
        *slot=None;*slot=Some(detect_id(samples)?);Ok(())
    }
    pub fn read(&self,chip:Chip,samples:u32)->Result<u16,Error>{
        let align=match chip{Chip::Zero=>self.zero,Chip::One=>self.one}.ok_or(Error::Identity)?;
        decode_samples(samples,align)
    }
}
pub const SI_ADDRESS_7BIT:u8=0x11;
/// Strict command shapes for current SI FM/AM subset, no patch or
/// arbitrary properties. Caller must enforce state, CTS and STC.
pub fn si_command_allowed(c:&[u8])->bool{
    match c{
        [0x01,0x10|0x11,0x05]|[0x10]|[0x11]|[0x14]=>true,
        [0x20,0,hi,lo,0]=>(6400..=10800).contains(&u16::from_be_bytes([*hi,*lo])),
        [0x40,0,hi,lo,0,0]=>(149..=30000).contains(&u16::from_be_bytes([*hi,*lo])),
        [0x22|0x42,1]|[0x23|0x43,0]=>true,
        [0x12,0,0x40,0,0,v]=>*v<=63,
        [0x12,0,0x40,1,0,0|3]=>true,
        _=>false,
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn bk_frames_refuse_pa_and_unknown_registers(){
        assert_eq!(bk_read_address(0x67),Ok(0xe7));
        assert_eq!(bk_rx_write_frame(0x30,0xbff1),Ok([0x30,0xbf,0xf1]));
        for (r,v) in [(0x36,0),(0x30,0xffff),(0x31,0),(0x7d,0)]{assert_eq!(bk_rx_write_frame(r,v),Err(Error::Forbidden));}
    }
    #[test]fn bench_gain_frames_are_bounded_and_not_generic_writes(){
        for percent in 0..=20{
            let [r,hi,lo]=bk_muted_gain_frame(percent).unwrap();
            assert_eq!(r,0x48);
            let word=u16::from_be_bytes([hi,lo]);
            assert_eq!(word&0xfc0f,0xb00f);
            assert!((word>>4)&63<=9);
            assert_eq!(bk_rx_write_frame(r,word),Err(Error::Forbidden));
        }
        assert_eq!(bk_muted_gain_frame(0),Ok([0x48,0xb0,0x0f]));
        assert_eq!(bk_muted_gain_frame(10),Ok([0x48,0xb0,0x4f]));
        assert_eq!(bk_muted_gain_frame(20),Ok([0x48,0xb0,0x9f]));
        for percent in 21..=255{assert_eq!(bk_muted_gain_frame(percent),Err(Error::Forbidden));}
        assert_eq!(bk_rx_write_frame(0x47,0x6142),Err(Error::Forbidden));
    }
    #[test]fn independent_alignment_and_failed_detection(){
        let mut a=Alignment::default();
        a.record(Chip::Zero,0x4829<<1).unwrap();a.record(Chip::One,0x4829).unwrap();
        assert_eq!(a.read(Chip::Zero,0x1234<<1),Ok(0x1234));
        assert_eq!(a.read(Chip::One,0x5678),Ok(0x5678));
        assert_eq!(a.record(Chip::One,0),Err(Error::Identity));
        assert_eq!(a.read(Chip::One,0x5678),Err(Error::Identity));
    }
    #[test]fn si_whitelist_checks_mode_and_range(){
        assert!(si_command_allowed(&[0x01,0x10,5]));
        assert!(si_command_allowed(&[0x12,0,0x40,0,0,63]));
        assert!(!si_command_allowed(&[0x12,0,0x40,0,0,64]));
        assert!(si_command_allowed(&[0x12,0,0x40,1,0,3]));
        assert!(!si_command_allowed(&[0x12,0,0x40,1,0,1]));
        assert!(si_command_allowed(&[0x20,0,0x26,0xde,0]));
        assert!(si_command_allowed(&[0x40,0,0x1b,0xbc,0,0]));
        for c in [&[0x01,0x31,5][..],&[0x12,0,0,0,0,0],&[0x40,0x40,0x1b,0xbc,0,0],&[0x20,0,0,0,0]]{assert!(!si_command_allowed(c));}
    }
}
