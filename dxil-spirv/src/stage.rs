use dxil_spirv_sys as sys;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShaderStage {
    Unknown,

    Vertex,

    Hull,

    Domain,

    Geometry,

    Pixel,

    Compute,

    Intersection,

    ClosestHit,

    Miss,

    AnyHit,

    RayGeneration,

    Callable,

    Amplification,

    Mesh,
}

impl From<sys::dxil_spv_shader_stage> for ShaderStage {
    fn from(value: sys::dxil_spv_shader_stage) -> Self {
        match value {
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_VERTEX => Self::Vertex,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_HULL => Self::Hull,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_DOMAIN => Self::Domain,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_GEOMETRY => Self::Geometry,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_PIXEL => Self::Pixel,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_COMPUTE => Self::Compute,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_INTERSECTION => Self::Intersection,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_CLOSEST_HIT => Self::ClosestHit,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_MISS => Self::Miss,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_ANY_HIT => Self::AnyHit,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_RAY_GENERATION => Self::RayGeneration,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_CALLABLE => Self::Callable,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_AMPLIFICATION => Self::Amplification,
            sys::dxil_spv_shader_stage_DXIL_SPV_STAGE_MESH => Self::Mesh,
            _ => Self::Unknown,
        }
    }
}
