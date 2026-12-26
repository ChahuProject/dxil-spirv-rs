use super::ir::{self, ModuleInfo, Variable};
use rspirv::dr::Module;
use rspirv::spirv::{Op, StorageClass};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub struct Stride4View {
    pub var_id: u32,

    pub struct_id: u32,

    pub member_index: u32,

    pub array_type_id: u32,

    pub array_len: u32,

    pub scalar_type_id: u32,

    pub total_bytes: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct Vec4Alias {
    pub var_id: u32,

    pub struct_id: u32,

    pub member_index: u32,

    pub array_len: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct AccessUse {
    pub function_idx: usize,

    pub block_idx: usize,

    pub inst_idx: usize,

    pub is_dynamic: bool,
}

#[derive(Debug)]
pub struct CbufferTarget {
    pub view: Stride4View,

    pub alias: Option<Vec4Alias>,

    pub accesses: Vec<AccessUse>,
}

#[derive(Debug)]
pub struct Skipped {
    pub var_id: u32,

    pub reason: &'static str,
}

fn get_u32_const(info: &ModuleInfo, const_id: u32) -> Option<u32> {
    info.constants.get(&const_id).copied()
}

fn find_stride4_view(info: &ModuleInfo, var: &Variable) -> Option<Stride4View> {
    if var.storage_class != StorageClass::Uniform {
        return None;
    }
    if !info.block_structs.contains(&var.struct_type) {
        return None;
    }
    let members = info.struct_members.get(&var.struct_type)?;
    if members.len() != 1 {
        return None;
    }
    let array_type = members[0];
    let (elem_type, len_const) = *info.array_info.get(&array_type)?;
    let scalar_type = info.scalar_base_32(elem_type)?;
    if info.array_strides.get(&array_type) != Some(&4) {
        return None;
    }
    if info.member_offsets.get(&(var.struct_type, 0)) != Some(&0) {
        return None;
    }
    let len = get_u32_const(info, len_const)?;
    if len == 0 || len % 4 != 0 {
        return None;
    }
    Some(Stride4View {
        var_id: var.id,
        struct_id: var.struct_type,
        member_index: 0,
        array_type_id: array_type,
        array_len: len,
        scalar_type_id: scalar_type,
        total_bytes: len * 4,
    })
}

fn find_vec4_alias(info: &ModuleInfo, view: &Stride4View) -> Option<Vec4Alias> {
    let binding = info.bindings.get(&view.var_id).copied();
    for var in &info.variables {
        if var.id == view.var_id {
            continue;
        }
        if var.storage_class != StorageClass::Uniform {
            continue;
        }
        if !info.block_structs.contains(&var.struct_type) {
            continue;
        }
        if info.bindings.get(&var.id).copied() != binding {
            continue;
        }
        let members = info.struct_members.get(&var.struct_type)?;
        if members.len() != 1 {
            continue;
        }
        let array_type = members[0];
        let (elem_type, len_const) = *info.array_info.get(&array_type)?;
        if !info.is_vec4_of_32(elem_type) {
            continue;
        }
        if info.array_strides.get(&array_type) != Some(&16) {
            continue;
        }
        if info.member_offsets.get(&(var.struct_type, 0)) != Some(&0) {
            continue;
        }
        let len = get_u32_const(info, len_const)?;
        if len * 16 != view.total_bytes {
            continue;
        }
        return Some(Vec4Alias {
            var_id: var.id,
            struct_id: var.struct_type,
            member_index: 0,
            array_len: len,
        });
    }
    None
}

fn collect_accesses(
    module: &Module,
    info: &ModuleInfo,
    view: &Stride4View,
) -> Option<Vec<AccessUse>> {
    let mut ac_by_id: HashMap<u32, AccessUse> = HashMap::new();
    for (f_idx, func) in module.functions.iter().enumerate() {
        for (b_idx, block) in func.blocks.iter().enumerate() {
            for (i_idx, inst) in block.instructions.iter().enumerate() {
                if matches!(inst.class.opcode, Op::AccessChain | Op::InBoundsAccessChain) {
                    let base = inst.operands.first().and_then(ir::as_id_ref)?;
                    if base != view.var_id {
                        continue;
                    }
                    let indices = &inst.operands[1..];
                    if indices.len() != 2 {
                        return None;
                    }

                    let member_const = ir::as_id_ref(&indices[0])?;
                    let member_value = get_u32_const(info, member_const).unwrap_or(u32::MAX);
                    if member_value != view.member_index {
                        return None;
                    }
                    let index = ir::as_id_ref(&indices[1])?;
                    let is_dynamic = !info.constants.contains_key(&index);
                    let ac_id = inst.result_id?;
                    ac_by_id.insert(
                        ac_id,
                        AccessUse {
                            function_idx: f_idx,
                            block_idx: b_idx,
                            inst_idx: i_idx,
                            is_dynamic,
                        },
                    );
                }
            }
        }
    }

    let mut verified: std::collections::HashSet<u32> = Default::default();

    for inst in &module.entry_points {
        for (pos, op) in inst.operands.iter().enumerate() {
            if ir::as_id_ref(op) == Some(view.var_id) && pos < 3 {
                return None;
            }
        }
    }

    for func in &module.functions {
        for block in &func.blocks {
            for inst in &block.instructions {
                for (pos, op) in inst.operands.iter().enumerate() {
                    let Some(id) = ir::as_id_ref(op) else {
                        continue;
                    };
                    if id == view.var_id {
                        let is_ac_base =
                            matches!(inst.class.opcode, Op::AccessChain | Op::InBoundsAccessChain)
                                && pos == 0;
                        if !is_ac_base {
                            return None;
                        }
                    }
                    if ac_by_id.contains_key(&id) {
                        match inst.class.opcode {
                            Op::Load => {
                                if inst.operands.first().and_then(ir::as_id_ref) != Some(id) {
                                    return None;
                                }

                                info.scalar_base_32(inst.result_type?)?;
                                verified.insert(id);
                            }
                            _ => return None,
                        }
                    }
                }
            }
        }
    }

    if verified.len() != ac_by_id.len() {
        return None;
    }

    Some(ac_by_id.into_values().collect())
}

pub fn find_targets(module: &Module, info: &ModuleInfo) -> (Vec<CbufferTarget>, Vec<Skipped>) {
    let mut targets = Vec::new();
    let mut skipped = Vec::new();

    for var in &info.variables {
        let Some(view) = find_stride4_view(info, var) else {
            continue;
        };
        let alias = find_vec4_alias(info, &view);
        match collect_accesses(module, info, &view) {
            Some(accesses) => targets.push(CbufferTarget {
                view,
                alias,
                accesses,
            }),
            None => skipped.push(Skipped {
                var_id: var.id,
                reason: "unsafe access pattern",
            }),
        }
    }

    (targets, skipped)
}
