pub mod detect;
mod error;
pub mod ir;
pub mod location;
mod rewrite;

pub use detect::{AccessUse, CbufferTarget, Skipped, Stride4View, Vec4Alias};
pub use error::HlslCompatError;
pub use ir::{ModuleInfo, ScalarKind, Variable, analyze};
pub use location::deduplicate_stage_output_locations;

use rspirv::binary::Assemble;

#[derive(Debug)]
pub struct NormalizeOutput {
    pub spirv: Vec<u32>,

    pub rewritten: usize,

    pub skipped: Vec<Skipped>,
}

pub fn vec4_align_cbuffers(spirv: &[u32]) -> Result<NormalizeOutput, HlslCompatError> {
    let mut loader = rspirv::dr::Loader::new();
    rspirv::binary::parse_words(spirv, &mut loader)
        .map_err(|e| HlslCompatError::InvalidSpirv(format!("failed to parse input module: {e}")))?;
    let mut module = loader.module();

    let info = ir::analyze(&module);
    let (targets, skipped) = detect::find_targets(&module, &info);

    if targets.is_empty() {
        return Ok(NormalizeOutput {
            spirv: spirv.to_vec(),
            rewritten: 0,
            skipped,
        });
    }

    let rewritten = rewrite::apply(&mut module, &targets)?;
    let output = module.assemble();

    Ok(NormalizeOutput {
        spirv: output,
        rewritten,
        skipped,
    })
}
