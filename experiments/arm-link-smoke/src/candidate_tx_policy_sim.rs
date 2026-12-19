//! Offline-only TX policy exercise. This is not a transmitter driver.
//! Fixed test data is synthetic. No GPIO, PA, microphone or RF writes.
//! This symbol must never be called from a device reset or treated as approval.
use zlink_core::{FrequencyHz,rx_plan::RxMode,tx_calibration_evidence::BenchRecord,
    tx_interlock::{Decision,Evidence,Interlock,Request}};

#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_tx_policy_sim()->u32 {
    let Some(frequency)=FrequencyHz::new(145_500_000)else{return 1;};
    let request=Request{frequency,mode:RxMode::Nfm,power_setting:0};
    let evidence=Evidence{calibration_integrity:true,
        bench_record:Some(BenchRecord{frequency_hz:145_500_000,power_setting:0,
            calibration_integrity:true,power_measured:true,deviation_measured:true,spurious_measured:true}),
        permitted_frequency_hz:Some(145_500_000),rf_path_verified:true,
        bench_verified:true,ptt_inputs_verified:true,hardware_fault:false};
    let Some(mut gate)=Interlock::new(100,50)else{return 2;};
    if gate.update(0,1,request,evidence)!=Decision::Locked{return 3;}
    if gate.update(1,0,request,evidence)!=Decision::Locked{return 4;}
    if gate.update(2,1,request,evidence)!=Decision::SimulatedPermit{return 5;}
    if gate.update(3,0,request,evidence)!=Decision::SimulatedStop{return 6;}
    0
}
