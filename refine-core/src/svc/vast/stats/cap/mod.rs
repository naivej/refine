#[cfg(feature = "dev")]
pub(crate) use delta::StatCapDeltaNosfsOptionsInt;
pub(crate) use delta::StatCapDeltaSrcKindsInt;
pub use delta::{StatCapDeltaNosfs, StatCapDeltaRegen, StatCapDeltaSrcKinds};
pub(crate) use sim::StatCapSimStaggerInt;
pub use sim::{StatCapSim, StatCapSimPyfa, StatCapSimPyfaError, StatCapSimStagger, StatCapSimTraceRequest};

use crate::{nd::NEffectGeneralOutputGetter, rd::REffectProjOpcSpec};

fn use_pyfa_nosferatu_drain(spec: &mut REffectProjOpcSpec<NEffectGeneralOutputGetter>) {
    if matches!(spec.base, NEffectGeneralOutputGetter::NeutNosf) {
        spec.base = NEffectGeneralOutputGetter::NeutNosfPyfa;
        spec.remote_limit_attr_id = None;
        spec.exact_resistance = true;
    }
}

mod cap_amount;
mod delta;
mod neut_resist;
mod sim;
