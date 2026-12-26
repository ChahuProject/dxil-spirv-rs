use super::detect::{AccessUse, CbufferTarget};
use super::error::HlslCompatError;
use rspirv::dr::{Instruction, Module, Operand};
use rspirv::spirv::{Op, StorageClass};
use std::collections::{BTreeSet, HashMap};

struct IdAlloc {
    bound: u32,
}

impl IdAlloc {
    fn new(bound: u32) -> Self {
        Self { bound }
    }

    fn alloc(&mut self) -> u32 {
        let id = self.bound;
        self.bound += 1;
        id
    }
}

fn find_u32_type(module: &Module) -> Option<u32> {
    module.types_global_values.iter().find_map(|inst| {
        if inst.class.opcode != Op::TypeInt {
            return None;
        }
        let width = match inst.operands.first()? {
            Operand::LiteralBit32(w) => *w,
            _ => return None,
        };
        let signed = match inst.operands.get(1)? {
            Operand::LiteralBit32(s) => *s,
            _ => return None,
        };
        if width == 32 && signed == 0 {
            inst.result_id
        } else {
            None
        }
    })
}

fn find_vec4_of(module: &Module, scalar_type: u32) -> Option<u32> {
    module.types_global_values.iter().find_map(|inst| {
        if inst.class.opcode != Op::TypeVector {
            return None;
        }
        let comp = match inst.operands.first()? {
            Operand::IdRef(c) => *c,
            _ => return None,
        };
        let count = match inst.operands.get(1)? {
            Operand::LiteralBit32(c) => *c,
            _ => return None,
        };
        if comp == scalar_type && count == 4 {
            inst.result_id
        } else {
            None
        }
    })
}

fn push_u32_constant(module: &mut Module, alloc: &mut IdAlloc, u32_type: u32, value: u32) -> u32 {
    let id = alloc.alloc();
    let inst = Instruction::new(
        Op::Constant,
        Some(u32_type),
        Some(id),
        vec![Operand::IdRef(value)],
    );
    module.types_global_values.push(inst);
    id
}

fn resolve_u32_const(module: &Module, u32_type: u32, const_id: u32) -> Option<u32> {
    module.types_global_values.iter().find_map(|inst| {
        if inst.class.opcode == Op::Constant
            && inst.result_id == Some(const_id)
            && inst.result_type == Some(u32_type)
        {
            match inst.operands.first() {
                Some(Operand::IdRef(v)) => Some(*v),
                Some(Operand::LiteralBit32(v)) => Some(*v),
                _ => None,
            }
        } else {
            None
        }
    })
}

fn ensure_u32_constant(module: &mut Module, alloc: &mut IdAlloc, u32_type: u32, value: u32) -> u32 {
    if let Some(existing) = module.types_global_values.iter().find_map(|inst| {
        if inst.class.opcode == Op::Constant && inst.result_type == Some(u32_type) {
            match inst.operands.first() {
                Some(Operand::IdRef(v)) if *v == value => inst.result_id,
                Some(Operand::LiteralBit32(v)) if *v == value => inst.result_id,
                _ => None,
            }
        } else {
            None
        }
    }) {
        return existing;
    }
    push_u32_constant(module, alloc, u32_type, value)
}

fn find_variable_pos(module: &Module, var_id: u32) -> Option<usize> {
    module
        .types_global_values
        .iter()
        .position(|inst| inst.class.opcode == Op::Variable && inst.result_id == Some(var_id))
}

#[allow(clippy::too_many_arguments)]
fn build_vec4_wrapper_type(
    module: &mut Module,
    alloc: &mut IdAlloc,
    u32_type: u32,
    scalar_type: u32,
    array_len: u32,
    var_pos: usize,
) -> Result<(u32, u32), HlslCompatError> {
    let len = array_len / 4;
    let len_const = alloc.alloc();
    let array_type = alloc.alloc();
    let struct_type = alloc.alloc();
    let pointer_type = alloc.alloc();

    let mut insert_vec4: Option<u32> = None;
    let mut vec4_to_move: Option<Instruction> = None;
    let vec4_type = match find_vec4_of(module, scalar_type) {
        Some(t) => {
            if let Some(p) = module
                .types_global_values
                .iter()
                .position(|i| i.result_id == Some(t))
            {
                if p > var_pos {
                    vec4_to_move = Some(module.types_global_values.remove(p));
                }
            }
            t
        }
        None => {
            let t = alloc.alloc();
            insert_vec4 = Some(t);
            t
        }
    };

    module.types_global_values.insert(
        var_pos,
        Instruction::new(
            Op::TypePointer,
            None,
            Some(pointer_type),
            vec![
                Operand::StorageClass(StorageClass::Uniform),
                Operand::IdRef(struct_type),
            ],
        ),
    );
    module.types_global_values.insert(
        var_pos,
        Instruction::new(
            Op::TypeStruct,
            None,
            Some(struct_type),
            vec![Operand::IdRef(array_type)],
        ),
    );
    module.types_global_values.insert(
        var_pos,
        Instruction::new(
            Op::TypeArray,
            None,
            Some(array_type),
            vec![Operand::IdRef(vec4_type), Operand::IdRef(len_const)],
        ),
    );
    module.types_global_values.insert(
        var_pos,
        Instruction::new(
            Op::Constant,
            Some(u32_type),
            Some(len_const),
            vec![Operand::IdRef(len)],
        ),
    );
    if let Some(t) = insert_vec4 {
        module.types_global_values.insert(
            var_pos,
            Instruction::new(
                Op::TypeVector,
                None,
                Some(t),
                vec![Operand::IdRef(scalar_type), Operand::LiteralBit32(4)],
            ),
        );
    } else if let Some(inst) = vec4_to_move {
        module.types_global_values.insert(var_pos, inst);
    }

    module.annotations.push(Instruction::new(
        Op::Decorate,
        None,
        None,
        vec![
            Operand::IdRef(struct_type),
            Operand::Decoration(rspirv::spirv::Decoration::Block),
        ],
    ));
    module.annotations.push(Instruction::new(
        Op::Decorate,
        None,
        None,
        vec![
            Operand::IdRef(array_type),
            Operand::Decoration(rspirv::spirv::Decoration::ArrayStride),
            Operand::LiteralBit32(16),
        ],
    ));
    module.annotations.push(Instruction::new(
        Op::MemberDecorate,
        None,
        None,
        vec![
            Operand::IdRef(struct_type),
            Operand::LiteralBit32(0),
            Operand::Decoration(rspirv::spirv::Decoration::Offset),
            Operand::LiteralBit32(0),
        ],
    ));

    Ok((struct_type, pointer_type))
}

fn remove_from_entry_point_interfaces(module: &mut Module, var_id: u32) {
    for ep in &mut module.entry_points {
        let mut new_ops = Vec::with_capacity(ep.operands.len());
        for (pos, op) in ep.operands.iter().enumerate() {
            if pos >= 3 && matches!(op, Operand::IdRef(id) if *id == var_id) {
                continue;
            }
            new_ops.push(op.clone());
        }
        ep.operands = new_ops;
    }
}

fn remove_var_metadata(module: &mut Module, var_id: u32) {
    module.annotations.retain(|inst| {
        !(inst.class.opcode == Op::Decorate
            && inst.operands.first().and_then(|o| match o {
                Operand::IdRef(id) => Some(*id),
                _ => None,
            }) == Some(var_id))
    });
    module.debug_names.retain(|inst| {
        !(inst.class.opcode == Op::Name
            && inst.operands.first().and_then(|o| match o {
                Operand::IdRef(id) => Some(*id),
                _ => None,
            }) == Some(var_id))
    });
}

#[allow(clippy::too_many_arguments)]
fn rewrite_accesses(
    module: &mut Module,
    alloc: &mut IdAlloc,
    u32_type: u32,
    plan: &mut [(u32, AccessUse)],
    member_const: u32,
    static_split: &HashMap<u32, (u32, u32)>,
    static_index_value: &HashMap<(usize, usize, usize), u32>,
    four_const: u32,
) {
    plan.sort_by_key(|(_, u)| std::cmp::Reverse((u.function_idx, u.block_idx, u.inst_idx)));

    type BlockPlan = Vec<(usize, u32, AccessUse)>;
    let mut by_block: HashMap<(usize, usize), BlockPlan> = HashMap::new();
    for (target_var, use_info) in plan.iter() {
        by_block
            .entry((use_info.function_idx, use_info.block_idx))
            .or_default()
            .push((use_info.inst_idx, *target_var, *use_info));
    }

    for ((f_idx, b_idx), entries) in by_block {
        let func = &mut module.functions[f_idx];
        let block = &mut func.blocks[b_idx];

        for (inst_idx, target_var, use_info) in entries {
            let orig = block.instructions[inst_idx].clone();

            let (div_id, mod_id) = if use_info.is_dynamic {
                let index_id = match orig.operands.get(2) {
                    Some(Operand::IdRef(id)) => *id,
                    _ => continue,
                };

                let div_id = alloc.alloc();
                let mod_id = alloc.alloc();
                let div = Instruction::new(
                    Op::UDiv,
                    Some(u32_type),
                    Some(div_id),
                    vec![Operand::IdRef(index_id), Operand::IdRef(four_const)],
                );
                let umod = Instruction::new(
                    Op::UMod,
                    Some(u32_type),
                    Some(mod_id),
                    vec![Operand::IdRef(index_id), Operand::IdRef(four_const)],
                );
                block.instructions.insert(inst_idx, div);
                block.instructions.insert(inst_idx + 1, umod);
                (div_id, mod_id)
            } else {
                let value = *static_index_value
                    .get(&(f_idx, b_idx, inst_idx))
                    .expect("static index must have been pre-scanned");
                let (div_id, mod_id) = *static_split
                    .get(&value)
                    .expect("static split constants must have been pre-created");
                (div_id, mod_id)
            };

            let new_ac = Instruction::new(
                orig.class.opcode,
                orig.result_type,
                orig.result_id,
                vec![
                    Operand::IdRef(target_var),
                    Operand::IdRef(member_const),
                    Operand::IdRef(div_id),
                    Operand::IdRef(mod_id),
                ],
            );

            if use_info.is_dynamic {
                block.instructions[inst_idx + 2] = new_ac;
            } else {
                block.instructions[inst_idx] = new_ac;
            }
        }
    }
}

pub fn apply(module: &mut Module, targets: &[CbufferTarget]) -> Result<usize, HlslCompatError> {
    let Some(u32_type) = find_u32_type(module) else {
        return Err(HlslCompatError::Unsupported(
            "module has no unsigned 32-bit integer type for index arithmetic".into(),
        ));
    };

    let bound = module
        .header
        .as_ref()
        .map(|h| h.bound)
        .ok_or_else(|| HlslCompatError::InvalidSpirv("missing module header".into()))?;
    let mut alloc = IdAlloc::new(bound);

    let mut static_values: BTreeSet<u32> = BTreeSet::new();
    let mut static_index_value: HashMap<(usize, usize, usize), u32> = HashMap::new();
    for target in targets {
        for ac in &target.accesses {
            let inst =
                &module.functions[ac.function_idx].blocks[ac.block_idx].instructions[ac.inst_idx];
            if let Some(Operand::IdRef(idx_id)) = inst.operands.get(2) {
                if let Some(value) = resolve_u32_const(module, u32_type, *idx_id) {
                    static_values.insert(value);
                    static_index_value.insert((ac.function_idx, ac.block_idx, ac.inst_idx), value);
                }
            }
        }
    }

    let mut static_split: HashMap<u32, (u32, u32)> = HashMap::new();
    for value in static_values {
        let div = push_u32_constant(module, &mut alloc, u32_type, value / 4);
        let m = push_u32_constant(module, &mut alloc, u32_type, value % 4);
        static_split.insert(value, (div, m));
    }

    let four_const = push_u32_constant(module, &mut alloc, u32_type, 4);

    let member_const = ensure_u32_constant(module, &mut alloc, u32_type, 0);

    let mut rewritten = 0usize;
    let mut plan: Vec<(u32, AccessUse)> = Vec::new();

    for target in targets {
        let view = &target.view;
        let target_var = match &target.alias {
            Some(alias) => alias.var_id,
            None => view.var_id,
        };

        let Some(var_pos) = find_variable_pos(module, view.var_id) else {
            continue;
        };

        if target.alias.is_none() {
            let (_, new_pointer) = build_vec4_wrapper_type(
                module,
                &mut alloc,
                u32_type,
                view.scalar_type_id,
                view.array_len,
                var_pos,
            )?;

            let var_pos = find_variable_pos(module, view.var_id).expect("variable still present");
            module.types_global_values[var_pos].result_type = Some(new_pointer);
        } else {
            remove_from_entry_point_interfaces(module, view.var_id);
            remove_var_metadata(module, view.var_id);
            let var_pos = find_variable_pos(module, view.var_id).expect("variable still present");
            module.types_global_values.remove(var_pos);
        }

        for ac in &target.accesses {
            plan.push((target_var, *ac));
        }
        rewritten += 1;
    }

    rewrite_accesses(
        module,
        &mut alloc,
        u32_type,
        &mut plan,
        member_const,
        &static_split,
        &static_index_value,
        four_const,
    );

    if let Some(header) = module.header.as_mut() {
        header.bound = alloc.bound;
    }

    Ok(rewritten)
}
