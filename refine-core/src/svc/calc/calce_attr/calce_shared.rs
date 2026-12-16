use crate::{
    PValue, UnitInterval, Value,
    ad::AAttrId,
    rd::RAttr,
    stats::StatCritOptions,
    svc::{
        Calc, SvcCtx,
        calc::{AggrMode, CalcOp, CtxModKey, CtxModifier, misc::ItemAttrData},
        err::UItemLoadedError,
    },
    ud::{UItem, UItemId},
};

impl Calc {
    pub(super) fn take_attr_mod_keys(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        item: &UItem,
        attr: &RAttr,
    ) -> Vec<CtxModKey> {
        let mut keys = self.reuse.ckeys.take();
        self.std
            .get_mods_for_affectee(&mut keys, item_uid, item, attr.rid, &ctx.u_data.fits);
        // Show the skill first as Pyfa does. Applying two rig drawbacks before
        // the skill can also change the rounded CPU cost by 0.01 tf.
        if keys.len() >= 2 && ctx.u_data.pyfa_fitting_rounding && attr.aid == AAttrId::CPU && !attr.penalizable {
            let mut skill = None;
            for (index, key) in keys.iter().enumerate() {
                let modifier = self.rmods.get_rmod(ctx.rmt(), key.rmod_id);
                if !matches!(modifier.op, CalcOp::PostPerc | CalcOp::PostPercImmune)
                    || !matches!(modifier.aggr_mode, AggrMode::Stack)
                {
                    return keys;
                }
                match ctx.u_data.items.get(modifier.affector_espec.item_uid) {
                    UItem::Skill(_) if skill.is_none() => skill = Some(index),
                    UItem::Rig(_) => (),
                    _ => return keys,
                }
            }
            if let Some(index) = skill {
                keys[..=index].rotate_right(1);
            }
        }
        keys
    }
    pub(super) fn get_item_data_with_err(&self, item_uid: UItemId) -> Result<&ItemAttrData, UItemLoadedError> {
        // All loaded items have attribute map created for them
        self.attrs
            .get_item_attr_data(item_uid)
            .ok_or(UItemLoadedError { item_uid })
    }
    pub(super) fn calc_resist_mult(&mut self, ctx: &SvcCtx, cmod: &CtxModifier) -> Option<UnitInterval> {
        let r_resist = cmod.rmod.proj_spec?.resist?;
        let projectee_uid = cmod.ctx.get_item_uid()?;
        let resist = r_resist.get_mult_by_projection(ctx, self, cmod.rmod.affector_espec.item_uid, projectee_uid)?;
        Some(resist)
    }
    pub(super) fn calc_proj_mult(&mut self, ctx: &SvcCtx, cmod: &CtxModifier) -> Option<PValue> {
        let item_uid = cmod.ctx.get_item_uid()?;
        let proj_mult_getter = cmod.rmod.proj_spec?.proj_mult?;
        let effect = ctx.u_data.r_data.get_effect_by_rid(cmod.rmod.affector_espec.effect_rid);
        let proj_data = ctx.eff_projs.get_proj_data(cmod.rmod.affector_espec, item_uid)?;
        Some(proj_mult_getter.get_proj_mult(
            ctx,
            self,
            cmod.rmod.affector_espec.item_uid,
            effect,
            item_uid,
            proj_data,
            StatCritOptions::default(),
        ))
    }
}

pub(super) fn get_base_attr_value(item: &UItem, attr: &RAttr) -> Value {
    // Fetch unmodified on-item attribute value, or use base attribute value if it is not available
    match item.get_r_item_flex_data().unwrap().attrs.get(&attr.rid) {
        Some(orig_val) => *orig_val,
        None => attr.def_val,
    }
}
