use crate::{
    ItemId, OptionalReload, PValue, UnitInterval, Value,
    stats::{
        FitStats, StatCapDeltaSrcKinds, StatCapSim, StatCapSimPyfa, StatCapSimPyfaError, StatCapSimStagger,
        StatCapSimTraceRequest, StatTimeOptions,
        err::{StatFitShipAppliedError, StatFitShipError},
    },
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> FitStats<'sol> {
    pub fn get_stat_cap_amount(&mut self) -> Result<PValue, StatFitShipError<!>> {
        Ok(self.get_ship_for_stats()?.get_stat_cap_amount()?)
    }
    /// Excluded items do not contribute to the delta directly. Indirect contributions are not
    /// covered by this.
    pub fn get_stat_cap_delta(
        &mut self,
        src_kinds: StatCapDeltaSrcKinds,
        time_options: StatTimeOptions,
        excluded_item_ids: &[ItemId],
    ) -> Result<Value, StatFitShipAppliedError<!>> {
        Ok(self
            .get_ship_for_stats()?
            .get_stat_cap_delta(src_kinds, time_options, excluded_item_ids)?)
    }
    pub fn get_stat_cap_sim(
        &mut self,
        cap_perc: UnitInterval,
        optional_reloads: Option<OptionalReload>,
        stagger: &StatCapSimStagger,
        nosf_projectee_item_id: Option<&ItemId>,
    ) -> Result<StatCapSim, StatFitShipAppliedError<!>> {
        Ok(self
            .get_ship_for_stats()?
            .get_stat_cap_sim(cap_perc, optional_reloads, stagger, nosf_projectee_item_id)?)
    }
    /// Evaluate capacitor stability and optional event data using the Pyfa compatibility trial.
    pub fn get_stat_cap_sim_pyfa(
        &mut self,
        factor_reload: bool,
        trace: Option<StatCapSimTraceRequest>,
    ) -> Result<StatCapSimPyfa, StatFitShipError<StatCapSimPyfaError>> {
        Ok(self.get_ship_for_stats()?.get_stat_cap_sim_pyfa(factor_reload, trace)?)
    }
    pub fn get_stat_neut_resist(&mut self) -> Result<UnitInterval, StatFitShipError<!>> {
        Ok(self.get_ship_for_stats()?.get_stat_neut_resist()?)
    }
}
