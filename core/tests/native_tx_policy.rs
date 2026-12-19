//! Run the exact offline TX policy exercise on the host. No RF interface exists.
#[path="../../experiments/arm-link-smoke/src/candidate_tx_policy_sim.rs"]
mod candidate_tx_policy_sim;

#[test]
fn simulated_tx_policy_requires_release_and_stops_on_release(){
    assert_eq!(candidate_tx_policy_sim::candidate_tx_policy_sim(),0);
}
