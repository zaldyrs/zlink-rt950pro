//! Fixed-capacity RX-only memory bank, no heap and no physical flash writes.
use crate::{FrequencyHz,rx_plan::{self,RxMode},rx_profiles::RxProfile};
pub const CAPACITY:usize=64;
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{Slot,Empty,Occupied,InvalidProfile,InvalidRecord,Checksum,Version}
#[derive(Clone,Debug,Eq,PartialEq)]
pub struct Bank{slots:[Option<RxProfile>;CAPACITY]}
impl Default for Bank{fn default()->Self{Self::new()}}
impl Bank{
    pub const fn new()->Self{Self{slots:[None;CAPACITY]}}
    fn checked(p:RxProfile,patch:bool)->Result<(),Error>{
        if p.volume>100||rx_plan::plan(p.frequency,p.mode,patch).is_err(){return Err(Error::InvalidProfile);}
        Ok(())
    }
    pub fn recall(&self,slot:usize)->Result<RxProfile,Error>{
        self.slots.get(slot).ok_or(Error::Slot)?.ok_or(Error::Empty)
    }
    pub fn save(&mut self,slot:usize,p:RxProfile,patch:bool,overwrite:bool)->Result<(),Error>{
        Self::checked(p,patch)?;
        let s=self.slots.get_mut(slot).ok_or(Error::Slot)?;
        if s.is_some()&&!overwrite{return Err(Error::Occupied);}
        *s=Some(p);Ok(())
    }
    pub fn delete(&mut self,slot:usize)->Result<(),Error>{
        let s=self.slots.get_mut(slot).ok_or(Error::Slot)?;
        if s.is_none(){return Err(Error::Empty);}
        *s=None;Ok(())
    }
    pub fn count(&self)->usize{self.slots.iter().filter(|s|s.is_some()).count()}
}
/// Portable eight-byte record. Reserved bytes must remain zero. This is
/// a serialization format, not a power-loss-safe flash journal.
pub fn encode(p:RxProfile)->[u8;8]{
    let hz=p.frequency.get().to_le_bytes();
    let mode=match p.mode{RxMode::Nfm=>1,RxMode::Wfm=>2,RxMode::Am=>3,RxMode::Usb=>4,RxMode::Lsb=>5,RxMode::Cw=>6};
    [hz[0],hz[1],hz[2],hz[3],mode,p.volume,0,0]
}
pub fn decode(r:[u8;8],patch:bool)->Result<RxProfile,Error>{
    if r[6]!=0||r[7]!=0{return Err(Error::InvalidRecord);}
    let frequency=FrequencyHz::new(u32::from_le_bytes([r[0],r[1],r[2],r[3]])).ok_or(Error::InvalidRecord)?;
    let mode=match r[4]{1=>RxMode::Nfm,2=>RxMode::Wfm,3=>RxMode::Am,4=>RxMode::Usb,5=>RxMode::Lsb,6=>RxMode::Cw,_=>return Err(Error::InvalidRecord)};
    let p=RxProfile{frequency,mode,volume:r[5]};
    Bank::checked(p,patch)?;Ok(p)
}
/// Fixed image: magic/version, generation, 64 records, CRC32.
/// All-zero records represent empty slots. No physical address is assigned.
pub const IMAGE_SIZE:usize=8+CAPACITY*8+4;
pub fn snapshot(bank:&Bank,generation:u32)->[u8;IMAGE_SIZE]{
    let mut image=[0u8;IMAGE_SIZE];
    image[..4].copy_from_slice(b"ZCM1");
    image[4..8].copy_from_slice(&generation.to_le_bytes());
    for (i,p) in bank.slots.iter().enumerate(){
        if let Some(p)=p{image[8+i*8..16+i*8].copy_from_slice(&encode(*p));}
    }
    let crc=crate::calibration::crc32(&image[..IMAGE_SIZE-4]);
    image[IMAGE_SIZE-4..].copy_from_slice(&crc.to_le_bytes());
    image
}
pub fn restore(image:&[u8;IMAGE_SIZE],patch:bool)->Result<(Bank,u32),Error>{
    if &image[..4]!=b"ZCM1"{return Err(Error::Version);}
    let stored=u32::from_le_bytes(image[IMAGE_SIZE-4..].try_into().map_err(|_|Error::InvalidRecord)?);
    if crate::calibration::crc32(&image[..IMAGE_SIZE-4])!=stored{return Err(Error::Checksum);}
    let generation=u32::from_le_bytes(image[4..8].try_into().map_err(|_|Error::InvalidRecord)?);
    let mut bank=Bank::new();
    for i in 0..CAPACITY{
        let record:[u8;8]=image[8+i*8..16+i*8].try_into().map_err(|_|Error::InvalidRecord)?;
        if record!=[0;8]{bank.save(i,decode(record,patch)?,patch,false)?;}
    }
    Ok((bank,generation))
}
/// Choose the newest valid copy. Reject ambiguous generations rather than
/// guessing, including equal generations with divergent contents.
pub fn recover(a:&[u8;IMAGE_SIZE],b:&[u8;IMAGE_SIZE],patch:bool)->Result<(Bank,u32),Error>{
    match (restore(a,patch),restore(b,patch)){
        (Ok(a),Err(_))=>Ok(a),(Err(_),Ok(b))=>Ok(b),
        (Ok(a),Ok(b))=>{
            let delta=a.1.wrapping_sub(b.1);
            if delta==0{return if a.0==b.0{Ok(a)}else{Err(Error::InvalidRecord)};}
            if delta==0x8000_0000{return Err(Error::InvalidRecord);}
            if delta<0x8000_0000{Ok(a)}else{Ok(b)}
        }
        (Err(e),Err(_))=>Err(e)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn p(hz:u32,mode:RxMode)->RxProfile{RxProfile{frequency:FrequencyHz::new(hz).unwrap(),mode,volume:40}}
    #[test]fn snapshot_recovery_rejects_every_single_byte_corruption(){
        let mut b=Bank::new();b.save(63,p(99_500_000,RxMode::Wfm),false,false).unwrap();
        let old=snapshot(&b,u32::MAX);
        b.save(0,p(145_500_000,RxMode::Nfm),false,false).unwrap();
        let new=snapshot(&b,0);
        assert_eq!(recover(&old,&new,false),Ok((b,0)));
        for i in 0..IMAGE_SIZE{
            let mut damaged=new;damaged[i]^=1;
            assert!(restore(&damaged,false).is_err());
            assert_eq!(recover(&old,&damaged,false),restore(&old,false));
        }
    }
    #[test]fn interrupted_copy_preserves_previous_snapshot(){
        let mut b=Bank::new();let old=snapshot(&b,5);
        b.save(0,p(145_500_000,RxMode::Nfm),false,false).unwrap();
        let new=snapshot(&b,6);
        for n in 0..IMAGE_SIZE{
            let mut partial=[0xff;IMAGE_SIZE];partial[..n].copy_from_slice(&new[..n]);
            assert_eq!(recover(&old,&partial,false),restore(&old,false));
        }
        assert_eq!(recover(&old,&new,false),Ok((b,6)));
    }
    #[test]fn save_recall_overwrite_delete_and_bounds(){
        let mut b=Bank::new();let a=p(145_500_000,RxMode::Nfm);let c=p(99_500_000,RxMode::Wfm);
        assert_eq!(b.recall(0),Err(Error::Empty));
        b.save(0,a,false,false).unwrap();
        assert_eq!(b.save(0,c,false,false),Err(Error::Occupied));
        assert_eq!(b.recall(0),Ok(a));
        b.save(0,c,false,true).unwrap();assert_eq!(b.recall(0),Ok(c));
        for i in 1..CAPACITY{b.save(i,a,false,false).unwrap();}
        assert_eq!(b.count(),CAPACITY);
        assert_eq!(b.save(CAPACITY,a,false,false),Err(Error::Slot));
        b.delete(0).unwrap();assert_eq!(b.recall(0),Err(Error::Empty));
        assert_eq!(b.count(),CAPACITY-1);
    }
    #[test]fn invalid_profiles_and_records_are_rejected(){
        let mut b=Bank::new();let a=p(145_500_000,RxMode::Nfm);b.save(0,a,false,false).unwrap();
        assert_eq!(b.save(0,p(700_000_000,RxMode::Nfm),false,true),Err(Error::InvalidProfile));
        assert_eq!(b.recall(0),Ok(a));
        assert_eq!(decode(encode(a),false),Ok(a));
        let mut r=encode(a);r[4]=255;assert_eq!(decode(r,false),Err(Error::InvalidRecord));
        let mut r=encode(a);r[5]=101;assert_eq!(decode(r,false),Err(Error::InvalidProfile));
        let mut r=encode(a);r[7]=1;assert_eq!(decode(r,false),Err(Error::InvalidRecord));
        let ssb=p(7_100_000,RxMode::Lsb);
        assert_eq!(decode(encode(ssb),false),Err(Error::InvalidProfile));
        assert_eq!(decode(encode(ssb),true),Ok(ssb));
    }
}
