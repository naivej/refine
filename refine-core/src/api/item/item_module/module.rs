use crate::{
    AttrId, Charge, Count, EffectId, FitId, ItemCommon, ItemSpoolInfo, ModuleRack, ModuleState, OptionalReload,
    RackPos, Spool, Value,
    ad::{AAttrId, AEffectId},
    api::ItemSealed,
    err::ItemAttrGetError,
    pyfa_graph::{MissileMagazine, RemoteRepairSchedule},
    sol::SolCore,
    svc::cycle::InfCount,
    ud::{UItemId, UModule},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
pub struct Module<'sol> {
    pub(super) sol: &'sol mut SolCore,
    pub(super) uid: UItemId,
}
impl<'sol> Module<'sol> {
    pub fn get_fit_id(&self) -> FitId {
        let fit_uid = get_u_module(self.sol, self.uid).get_fit_uid();
        self.sol.u_data.fits.ext_id_by_int_id(fit_uid)
    }
    pub fn get_state(&self) -> ModuleState {
        get_u_module(self.sol, self.uid).get_module_state()
    }
    /// Read Pyfa's fitted capacitor need per cycle. An active Nosferatu displays
    /// its fitted transfer as a negative cost.
    pub fn get_pyfa_capacitor_need(&mut self) -> Result<Value, ItemAttrGetError> {
        let effect = EffectId::from_aid(AEffectId::ENERGY_NOSF_FALLOFF);
        if self
            .iter_effects()
            .is_ok_and(|mut effects| effects.any(|(id, info)| id == effect && info.running))
        {
            return self
                .get_attr(&AttrId::from_aid(AAttrId::POWER_TRANSFER_AMOUNT))
                .map(|values| -values.modified);
        }
        self.get_attr(&AttrId::from_aid(AAttrId::CAPACITOR_NEED))
            .map(|values| values.modified)
    }
    pub fn get_rack(&self) -> ModuleRack {
        get_u_module(self.sol, self.uid).get_rack()
    }
    pub fn get_pos(&self) -> RackPos {
        get_u_module(self.sol, self.uid).get_pos()
    }
    pub fn get_charge(&mut self) -> Option<Charge<'_>> {
        get_u_module(self.sol, self.uid)
            .get_charge_uid()
            .map(|charge_uid| Charge::new(self.sol, charge_uid))
    }
    pub fn get_charge_count(&self) -> Option<Count> {
        get_u_module(self.sol, self.uid).get_charge_count(&self.sol.u_data)
    }
    pub fn get_spool_override(&self) -> Option<Spool> {
        get_u_module(self.sol, self.uid).get_spool_override()
    }
    pub fn get_spool_info_effective(&mut self) -> Option<ItemSpoolInfo> {
        self.sol.svc.get_item_spool_info_effective(&self.sol.u_data, self.uid)
    }
    pub fn get_optional_reload_override(&self) -> Option<OptionalReload> {
        get_u_module(self.sol, self.uid).get_optional_reload_override()
    }
    pub fn get_optional_reload_effective(&self) -> Option<OptionalReload> {
        match get_u_module(self.sol, self.uid).get_r_item_base()?.has_optional_reload {
            true => Some(self.sol.u_data.get_item_optional_reload_resolved(self.uid, None)),
            false => None,
        }
    }
    pub fn get_charged_cycle_count(&mut self) -> Option<Count> {
        let savepoint = self.sol.internal_active_stat_prepare(self.uid);
        self.sol.reuse.cseq_cache.clear();
        let result =
            match self
                .sol
                .svc
                .get_item_charged_cycle_count(&mut self.sol.reuse.cseq_cache, &self.sol.u_data, self.uid)
            {
                Some(InfCount::Count(count)) => Some(count),
                _ => None,
            };
        self.sol.internal_tx_rollback(savepoint);
        result
    }
    /// Return the immediate output and duration of an ordinary uninterrupted shield-repair cycle.
    /// Returns None for unsupported cycle shapes or outputs.
    pub fn get_pyfa_simple_shield_cycle(&mut self) -> Option<(f64, f64)> {
        let cycle = self.get_pyfa_shield_schedule(false)?.cycle;
        Some((cycle.duration_s, cycle.amount_hp))
    }
    /// Return the fully charged cycle and reload of a repeating ancillary shield repair.
    pub fn get_pyfa_ancillary_shield_schedule(&mut self) -> Option<RemoteRepairSchedule> {
        self.get_pyfa_shield_schedule(true)
    }
    fn get_pyfa_shield_schedule(&mut self, ancillary: bool) -> Option<RemoteRepairSchedule> {
        let savepoint = self.sol.internal_active_stat_prepare(self.uid);
        self.sol.reuse.cseq_cache.clear();
        let result = self.sol.svc.get_item_pyfa_shield_schedule(
            &mut self.sol.reuse.cseq_cache,
            &self.sol.u_data,
            self.uid,
            ancillary,
        );
        self.sol.internal_tx_rollback(savepoint);
        result
    }
    /// Return the repeating, fully charged missile magazine and reload.
    pub fn get_pyfa_missile_magazine(&mut self) -> Option<MissileMagazine> {
        let savepoint = self.sol.internal_active_stat_prepare(self.uid);
        self.sol.reuse.cseq_cache.clear();
        let result =
            self.sol
                .svc
                .get_item_pyfa_missile_magazine(&mut self.sol.reuse.cseq_cache, &self.sol.u_data, self.uid);
        self.sol.internal_tx_rollback(savepoint);
        result
    }
}
impl<'sol> ItemCommon for Module<'sol> {}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<'sol> Module<'sol> {
    pub(in crate::api) fn new(sol: &'sol mut SolCore, uid: UItemId) -> Self {
        Self { sol, uid }
    }
}
impl<'sol> ItemSealed for Module<'sol> {
    fn get_uid(&self) -> UItemId {
        self.uid
    }
    fn get_sol(&self) -> &SolCore {
        self.sol
    }
    fn get_sol_mut(&mut self) -> &mut SolCore {
        self.sol
    }
}

fn get_u_module(sol: &SolCore, module_uid: UItemId) -> &UModule {
    sol.u_data.items.get(module_uid).dc_module().unwrap()
}
