use super::NormalizeOutput;
use super::error::HlslCompatError;
use super::ir::as_id_ref;
use rspirv::binary::Assemble;
use rspirv::dr::{Instruction, Module, Operand};
use rspirv::spirv::{Decoration, Op, StorageClass};
use std::collections::{HashMap, HashSet};

fn collect_output_locations(module: &Module) -> (Vec<u32>, HashMap<u32, u32>, HashSet<u32>) {
    let mut output_vars = Vec::new();
    let mut locations = HashMap::new();
    let mut builtins = HashSet::new();

    for inst in &module.types_global_values {
        if inst.class.opcode == Op::Variable {
            let storage = inst.operands.first().and_then(|op| match op {
                Operand::StorageClass(sc) => Some(*sc),
                _ => None,
            });
            if storage == Some(StorageClass::Output) {
                if let Some(id) = inst.result_id {
                    output_vars.push(id);
                }
            }
        }
    }

    for inst in &module.annotations {
        if inst.class.opcode != Op::Decorate {
            continue;
        }
        let Some(target) = as_id_ref(inst.operands.first().unwrap()) else {
            continue;
        };
        let Some(Operand::Decoration(dec)) = inst.operands.get(1) else {
            continue;
        };
        match dec {
            Decoration::Location => {
                if let Some(Operand::LiteralBit32(v)) = inst.operands.get(2) {
                    locations.insert(target, *v);
                }
            }
            Decoration::BuiltIn => {
                builtins.insert(target);
            }
            _ => {}
        }
    }

    (output_vars, locations, builtins)
}

pub fn deduplicate_stage_output_locations(
    spirv: &[u32],
) -> Result<NormalizeOutput, HlslCompatError> {
    let mut loader = rspirv::dr::Loader::new();
    rspirv::binary::parse_words(spirv, &mut loader)
        .map_err(|e| HlslCompatError::InvalidSpirv(format!("failed to parse input module: {e}")))?;
    let mut module = loader.module();

    let (output_vars, locations, builtins) = collect_output_locations(&module);

    let mut mut_used: HashSet<u32> = locations
        .iter()
        .filter(|(var, _)| !builtins.contains(var))
        .map(|(_, loc)| *loc)
        .collect();
    let mut seen: HashSet<u32> = HashSet::new();
    let mut assigned: HashMap<u32, u32> = HashMap::new();

    for var in &output_vars {
        if builtins.contains(var) {
            continue;
        }
        let Some(loc) = locations.get(var).copied() else {
            continue;
        };
        if seen.insert(loc) {
            continue;
        }

        let new_loc = next_free(&mut_used);
        mut_used.insert(new_loc);
        assigned.insert(*var, new_loc);
    }

    if assigned.is_empty() {
        return Ok(NormalizeOutput {
            spirv: spirv.to_vec(),
            rewritten: 0,
            skipped: vec![],
        });
    }

    let mut annotations: Vec<Instruction> = module
        .annotations
        .iter()
        .filter(|inst| {
            !(inst.class.opcode == Op::Decorate
                && as_id_ref(inst.operands.first().unwrap())
                    .is_some_and(|id| assigned.contains_key(&id))
                && matches!(
                    inst.operands.get(1),
                    Some(Operand::Decoration(Decoration::Location))
                ))
        })
        .cloned()
        .collect();

    let mut new_ids: Vec<u32> = assigned.keys().copied().collect();
    new_ids.sort_unstable();
    for var_id in new_ids {
        annotations.push(Instruction::new(
            Op::Decorate,
            None,
            None,
            vec![
                Operand::IdRef(var_id),
                Operand::Decoration(Decoration::Location),
                Operand::LiteralBit32(assigned[&var_id]),
            ],
        ));
    }
    module.annotations = annotations;

    Ok(NormalizeOutput {
        spirv: module.assemble(),
        rewritten: assigned.len(),
        skipped: vec![],
    })
}

fn next_free(used: &HashSet<u32>) -> u32 {
    let mut candidate = used.iter().copied().max().unwrap_or(0) + 1;
    while used.contains(&candidate) {
        candidate += 1;
    }
    candidate
}

#[cfg(test)]
mod tests {
    use super::*;
    use rspirv::binary::Assemble;
    use rspirv::dr::{Builder, Operand};
    use rspirv::spirv::{
        AddressingModel, Capability, Decoration, ExecutionModel, FunctionControl, MemoryModel,
        StorageClass,
    };

    fn build_collision_module() -> Vec<u32> {
        let mut b = Builder::new();
        b.memory_model(AddressingModel::Logical, MemoryModel::GLSL450);
        b.capability(Capability::Shader);

        let void = b.type_void();
        let f32 = b.type_float(32, None);
        let vec2 = b.type_vector(f32, 2);
        let ptr_out_vec2 = b.type_pointer(None, StorageClass::Output, vec2);
        let ptr_out_f32 = b.type_pointer(None, StorageClass::Output, f32);

        let out_xy = b.variable(ptr_out_vec2, None, StorageClass::Output, None);
        let out_z = b.variable(ptr_out_f32, None, StorageClass::Output, None);
        b.decorate(out_xy, Decoration::Location, [Operand::LiteralBit32(0)]);
        b.decorate(out_z, Decoration::Location, [Operand::LiteralBit32(0)]);
        b.decorate(out_z, Decoration::Component, [Operand::LiteralBit32(2)]);

        let ftype = b.type_function(void, vec![]);
        let func = b
            .begin_function(void, None, FunctionControl::NONE, ftype)
            .unwrap();
        b.entry_point(ExecutionModel::Vertex, func, "main", []);
        b.begin_block(None).unwrap();
        b.ret().unwrap();
        b.end_function().unwrap();

        b.module().clone().assemble()
    }

    #[test]
    fn relocates_colliding_outputs() {
        let spirv = build_collision_module();
        let out = deduplicate_stage_output_locations(&spirv).expect("pass");
        assert_eq!(out.rewritten, 1, "one variable should be relocated");
        assert_ne!(out.spirv, spirv, "output must differ from input");

        let (_, locations, _) = collect_output_locations(&loader_module(&out.spirv));
        let values: Vec<u32> = locations.values().copied().collect();
        assert_eq!(values.len(), 2);
        assert_ne!(values[0], values[1], "locations must be unique");
        assert!(values.contains(&0), "first variable keeps location 0");
    }

    #[test]
    fn noop_without_collisions() {
        let spirv = build_collision_module();
        let out = deduplicate_stage_output_locations(&spirv).expect("pass");
        let out2 = deduplicate_stage_output_locations(&out.spirv).expect("pass");
        assert_eq!(out2.rewritten, 0, "second pass must be a no-op");
        assert_eq!(out2.spirv, out.spirv, "idempotent");
    }

    #[test]
    fn invalid_input_errors() {
        assert!(deduplicate_stage_output_locations(&[]).is_err());
    }

    fn loader_module(spirv: &[u32]) -> Module {
        let mut loader = rspirv::dr::Loader::new();
        rspirv::binary::parse_words(spirv, &mut loader).expect("parse");
        loader.module()
    }
}
