//! TX calibration evidence model. No undocumented byte interpretation,
//! PA settings, interpolation, or hardware actions.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum Error{MissingIntegrity,MissingPowerMeasurements,MissingDeviationMeasurements,MissingSpuriousMeasurements,WrongFrequency,WrongPower}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct BenchRecord{
    pub frequency_hz:u32,pub power_setting:u8,
    pub calibration_integrity:bool,pub power_measured:bool,
    pub deviation_measured:bool,pub spurious_measured:bool,
}
/// Exact match only. This does not establish acceptable measurement values
/// or authorize transmission. It is a checklist for a future reviewed record.
pub fn review(r:BenchRecord,hz:u32,power:u8)->Result<(),Error>{
    if !r.calibration_integrity{return Err(Error::MissingIntegrity);}
    if r.frequency_hz!=hz{return Err(Error::WrongFrequency);}
    if r.power_setting!=power{return Err(Error::WrongPower);}
    if !r.power_measured{return Err(Error::MissingPowerMeasurements);}
    if !r.deviation_measured{return Err(Error::MissingDeviationMeasurements);}
    if !r.spurious_measured{return Err(Error::MissingSpuriousMeasurements);}
    Ok(())
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn integrity_alone_is_not_power_calibration(){
        let r=BenchRecord{frequency_hz:145_500_000,power_setting:0,calibration_integrity:true,power_measured:false,deviation_measured:false,spurious_measured:false};
        assert_eq!(review(r,145_500_000,0),Err(Error::MissingPowerMeasurements));
    }
    #[test]fn exact_frequency_and_power_required(){
        let r=BenchRecord{frequency_hz:145_500_000,power_setting:0,calibration_integrity:true,power_measured:true,deviation_measured:true,spurious_measured:true};
        assert_eq!(review(r,145_500_000,0),Ok(()));
        assert_eq!(review(r,145_525_000,0),Err(Error::WrongFrequency));
        assert_eq!(review(r,145_500_000,1),Err(Error::WrongPower));
    }
}
