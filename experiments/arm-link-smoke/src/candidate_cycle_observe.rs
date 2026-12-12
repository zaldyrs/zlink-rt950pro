//! Offline read-only DWT observation. Not called from reset, and not proof of
//! a verified clock, elapsed wall time, watchdog status or electrical safety.
use zlink_core::cycle_elapsed::CycleElapsed;
const DEMCR:usize=0xe000_edfc;
const DWT_CTRL:usize=0xe000_1000;
const DWT_CYCCNT:usize=0xe000_1004;
#[cfg(not(test))]
fn read(a:usize)->u32{unsafe{core::ptr::read_volatile(a as *const u32)}}
#[cfg(test)]
fn read(a:usize)->u32{super::fake_cycle::read(a)}

/// Shared read-only counter boundary for elapsed-time consumers. A loss of
/// trace or counter availability is latched; no register writes occur.
struct RawCycleSource{fault:bool}
impl RawCycleSource{
    fn new()->Self{Self{fault:false}}
    fn sample(&mut self)->Result<u32,()>{
        self.sample_with(read)
    }
    fn sample_with(&mut self,mut read_reg:impl FnMut(usize)->u32)->Result<u32,()>{
        if self.fault{return Err(());}
        let trace=read_reg(DEMCR);let ctrl=read_reg(DWT_CTRL);
        if trace&(1<<24)==0 || ctrl&1==0 || ctrl&(1<<25)!=0{
            self.fault=true;return Err(());
        }
        let count=read_reg(DWT_CYCCNT);
        // Reject a detectable loss of availability during the observation.
        let trace=read_reg(DEMCR);let ctrl=read_reg(DWT_CTRL);
        if trace&(1<<24)==0 || ctrl&1==0 || ctrl&(1<<25)!=0{
            self.fault=true;return Err(());
        }
        Ok(count)
    }
}

/// Abstract task operations for an offline supervised counter exercise.
/// This interface supplies no hardware watchdog or receiver implementation.
#[cfg(test)]
pub(crate) trait SupervisedTasks {
    fn step(&mut self, task: zlink_core::runtime_supervisor::Task) -> Result<(), zlink_core::runtime_supervisor::Fault>;
    fn feed(&mut self) -> bool;
    fn isolate(&mut self);
}

#[cfg(test)]
pub(crate) struct SupervisedCounter<T> {
    raw: RawCycleSource,
    tasks: T,
}

#[cfg(test)]
impl<T: SupervisedTasks> SupervisedCounter<T> {
    pub(crate) fn start(tasks:T,hz:u32,max_gap:u32)
        -> Result<zlink_core::runtime_supervisor::CounterCycle<Self>,zlink_core::runtime_supervisor::Fault>
    {
        use zlink_core::runtime_supervisor::{CounterCycle,Fault};
        let mut backend=Self{raw:RawCycleSource::new(),tasks};
        let first=match backend.raw.sample(){
            Ok(first)=>first,
            Err(_)=>{backend.tasks.isolate();return Err(Fault::External);}
        };
        // Validate before moving the backend into the adapter, so failed
        // configuration can still request isolation.
        if CycleElapsed::new(hz,max_gap,first).is_err(){
            backend.tasks.isolate();return Err(Fault::External);
        }
        CounterCycle::new(backend,hz,max_gap,first).map_err(|_|Fault::External)
    }
    pub(crate) fn into_tasks(self)->T{self.tasks}
}

#[cfg(test)]
impl<T:SupervisedTasks> zlink_core::runtime_supervisor::CounterBackend for SupervisedCounter<T>{
    fn counter(&mut self)->Result<u32,zlink_core::runtime_supervisor::Fault>{
        self.raw.sample().map_err(|_|zlink_core::runtime_supervisor::Fault::External)
    }
    fn step(&mut self,task:zlink_core::runtime_supervisor::Task)->Result<(),zlink_core::runtime_supervisor::Fault>{self.tasks.step(task)}
    fn feed(&mut self)->bool{self.tasks.feed()}
    fn isolate(&mut self){self.tasks.isolate();}
}

/// Read-only source. The exact frequency and the maximum permitted observation
/// gap are caller assumptions; neither is established by this type.
pub(crate) struct CycleSource{raw:RawCycleSource,elapsed:CycleElapsed,fault:bool}
impl CycleSource{
    pub(crate) fn new(hz:u32,max_gap:u32)->Result<Self,()>{
        let mut raw=RawCycleSource::new();
        let first=raw.sample()?;
        Ok(Self{raw,elapsed:CycleElapsed::new(hz,max_gap,first).map_err(|_|())?,fault:false})
    }
    pub(crate) fn sample(&mut self)->Result<u64,()>{
        if self.fault{return Err(());}
        let count=match self.raw.sample(){Ok(count)=>count,Err(_)=>{self.fault=true;return Err(());}};
        match self.elapsed.sample(count){Ok(ms)=>Ok(ms),Err(_)=>{self.fault=true;Err(())}}
    }
}

/// Read an already running DWT counter. Never enable, reset or write DWT,
/// watchdog, clock, option bytes or other peripheral state. `hz` is a caller
/// hypothesis until independently measured; `polls` is a read-count bound.
#[unsafe(no_mangle)]
#[unsafe(link_section=".offline_candidate")]
pub extern "C" fn candidate_cycle_observe(hz:u32,max_gap:u32,polls:u8)->u32{
    if !(1..=64).contains(&polls){return 1<<31;}
    let Ok(mut elapsed)=CycleSource::new(hz,max_gap)else{return 1<<31;};
    let mut ms=0;
    for _ in 0..polls{
        let Ok(next)=elapsed.sample()else{return 1<<31;};
        ms=next;
    }
    if ms>=u64::from(1u32<<31){1<<31}else{ms as u32}
}
