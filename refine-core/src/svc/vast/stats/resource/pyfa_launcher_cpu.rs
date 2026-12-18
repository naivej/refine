//! Pyfa applies Weapon Upgrades before the CPU drawbacks of launcher rigs.
use crate::{
    AddMode, AttrId, EveAttrId, ItemCommon, ItemTypeId, ModuleRack, ModuleState,
    OptionExt::Enabled,
    SkillLevel, SolOwned, Src,
    ed::{err::EveDataHandlerError, *},
    val::{ValKind, ValOptions},
};

#[derive(Debug)]
struct Data {
    launcher: i32,
    cpu: f64,
    level: i32,
    operation: i32,
}

impl EveDataHandlerCore for Data {
    fn get_data(&self) -> Result<EData, EveDataHandlerError> {
        let mut data = EData::new();
        for (id, group, category) in [
            (602, 25, 6),
            (self.launcher, 509, 7),
            (3318, 1216, 16),
            (3319, 256, 16),
            (31604, 779, 7),
        ] {
            let group_id = EItemGrpId::from_i32(group);
            data.groups.data.push(EItemGroup {
                id: group_id,
                category_id: EItemCatId::from_i32(category),
            });
            data.items.data.push(EItem {
                id: EItemId::from_i32(id),
                group_id,
                is_dynamic: false,
                capacity: None,
                mass: None,
                radius: None,
                volume: None,
            });
        }
        // Use the fitted percentages recorded in Pyfa to isolate modifier order.
        for (item, attr, value) in [
            (602, 48, 19.84),
            (602, 1132, 150.0),
            (31604, 1153, 100.0),
            (602, 14, 4.0),
            (self.launcher, 50, self.cpu),
            (self.launcher, 182, 3319.0),
            (self.launcher, 277, 1.0),
            (3318, 310, -5.0 * f64::from(self.level)),
            (31604, 1138, 5.0),
            (3318, 280, 0.0),
        ] {
            let attr_id = EAttrId::from_i32(attr);
            data.attrs.data.push(EAttr {
                id: attr_id,
                stackable: true,
                high_is_good: attr != 50,
                default_value: EFloat::from_f64(0.0),
                min_attr_id: None,
                max_attr_id: None,
            });
            data.item_attrs.data.push(EItemAttr {
                item_id: EItemId::from_i32(item),
                attr_id,
                value: EFloat::from_f64(value),
            });
        }
        for (item, id, source) in [
            (self.launcher, 12, None),
            (31604, 2663, None),
            (31604, 2714, Some(1138)),
            (3318, 677, Some(310)),
        ] {
            let mods = source
                .into_iter()
                .map(|source| EEffectMod {
                    func: "LocationRequiredSkillModifier".into(),
                    args: [
                        ("domain", EPrimitive::String("shipID".into())),
                        ("modifyingAttributeID", EPrimitive::Int(source)),
                        ("modifiedAttributeID", EPrimitive::Int(50)),
                        ("operation", EPrimitive::Int(self.operation)),
                        ("skillTypeID", EPrimitive::Int(3319)),
                    ]
                    .into_iter()
                    .map(|(name, value)| EEffectModArg {
                        name: name.into(),
                        value,
                    })
                    .collect(),
                })
                .collect();
            let effect_id = EEffectId::from_i32(id);
            data.effects.data.push(EEffect {
                id: effect_id,
                category_id: EEffectCatId::from_i32(0),
                is_assistance: false,
                is_offensive: false,
                discharge_attr_id: None,
                duration_attr_id: None,
                range_attr_id: None,
                falloff_attr_id: None,
                tracking_attr_id: None,
                usage_chance_attr_id: None,
                resist_attr_id: None,
                mods,
            });
            data.item_effects.data.push(EItemEffect {
                item_id: EItemId::from_i32(item),
                effect_id,
                is_default: false,
            });
        }
        Ok(data)
    }
    fn get_data_version(&self) -> Result<String, EveDataHandlerError> {
        Ok("fitted rig and weapon upgrade order".into())
    }
}

#[test]
fn launcher_cpu_is_independent_of_other_offline_modules() {
    // Rufa marks both percentages stacking-immune (8). Raw dogma uses PostPerc (6).
    for operation in [8, 6] {
        check_launcher_cpu(operation);
    }
}

#[test]
fn disabling_a_rig_frees_calibration_only_in_pyfa_fits() {
    let data = Data {
        launcher: 2404,
        cpu: 24.0,
        level: 5,
        operation: 8,
    };
    let src = Src::new(&data.into(), None).unwrap();
    let options = ValOptions::with_override_capacity(false, 1).with_override(ValKind::Calibration, Enabled);
    for (mut sol, pyfa) in [
        (SolOwned::new(&src), false),
        (SolOwned::new_with_pyfa_fitting(&src), true),
        (SolOwned::new_with_pyfa_compatibility(&src), true),
    ] {
        let mut fit = sol.add_fit();
        let id = fit.get_fit_id();
        fit.set_ship(ItemTypeId::from_i32(602), None, None);
        let rig = ItemTypeId::from_i32(31604);
        fit.add_rig(AddMode::Append, rig).unwrap();
        let second = fit.add_rig(AddMode::Append, rig).unwrap().get_item_id();
        for enabled in [true, false, true] {
            sol.get_rig(&second).unwrap().set_state(enabled);
            let mut fit = sol.get_fit(&id).unwrap();
            let valid = pyfa && !enabled;
            assert_eq!(
                fit.stats().get_stat_calibration().used.into_f64(),
                if valid { 100.0 } else { 200.0 }
            );
            assert_eq!(fit.validate_fast(&options), valid);
            assert_eq!(fit.validate_verbose(&options).calibration.is_failed(), !valid);
        }
    }
}

fn check_launcher_cpu(operation: i32) {
    let cpu = AttrId::Eve(EveAttrId::from_i32(50));
    let options = ValOptions::with_override_capacity(false, 1).with_override(ValKind::Cpu, Enabled);
    // Gallows at level 1 distinguishes Python rounding from native half-up rounding.
    for (launcher, base, level, costs) in [
        (2404, 24.0, 5, [18.0, 18.9, 19.85]),
        (20595, 14.0, 1, [13.30, 13.96, 14.66]),
    ] {
        let src = Src::new(
            &Data {
                launcher,
                cpu: base,
                level,
                operation,
            }
            .into(),
            None,
        )
        .unwrap();
        let type_id = ItemTypeId::from_i32(launcher);
        // One offline launcher used to place the skill after both rigs.
        for offset in [1, 0, 2] {
            for (rigs, cost) in costs.into_iter().enumerate() {
                for (mut sol, pyfa) in [
                    (SolOwned::new(&src), false),
                    (SolOwned::new_with_pyfa_fitting(&src), true),
                ] {
                    let mut fit = sol.add_fit();
                    fit.set_ship(ItemTypeId::from_i32(602), None, None);
                    for _ in 0..offset {
                        fit.add_module(ModuleRack::High, AddMode::Equip, type_id, ModuleState::Offline)
                            .unwrap();
                    }
                    fit.add_skill(ItemTypeId::from_i32(3318), SkillLevel::from_i32_checked(level).unwrap())
                        .unwrap();
                    let online = fit
                        .add_module(ModuleRack::High, AddMode::Equip, type_id, ModuleState::Online)
                        .unwrap()
                        .get_item_id();
                    for _ in 0..rigs {
                        fit.add_rig(AddMode::Append, ItemTypeId::from_i32(31604)).unwrap();
                    }
                    let want = if !pyfa && launcher == 20595 && rigs == 1 {
                        13.97
                    } else {
                        cost
                    };
                    let stat = fit.stats().get_stat_cpu();
                    assert_eq!(
                        stat.used.into_f64(),
                        want,
                        "op {operation}, launcher {launcher}, rigs {rigs}, offset {offset}, Pyfa {pyfa}"
                    );
                    // An output just below 19.85 catches disagreement with the validator.
                    assert_eq!(stat.output.unwrap().into_f64(), 19.84);
                    assert_eq!(fit.validate_fast(&options), want <= 19.84);
                    assert_eq!(fit.validate_verbose(&options).cpu.is_failed(), want > 19.84);
                    let mut module = sol.get_module(&online).unwrap();
                    assert_eq!(module.get_attr(&cpu).unwrap().modified.into_f64(), want);
                    if pyfa {
                        let modifiers = module.iter_attr_modifiers(&cpu).unwrap();
                        let order: Vec<_> = modifiers.map(|m| m.initial_str.into_f64()).collect();
                        assert_eq!(order, [-5.0 * f64::from(level), 5.0, 5.0][..=rigs]);
                    }
                }
            }
        }
    }
}
