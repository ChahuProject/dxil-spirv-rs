use dxil_spirv_sys as sys;
use std::ffi::{CString, c_uint};

#[derive(Debug, Clone, PartialEq)]
pub enum ConverterOption {
    ShaderDemoteToHelper {
        supported: bool,
    },

    DualSourceBlending {
        enabled: bool,
    },

    OutputSwizzle {
        swizzles: Vec<u32>,
    },

    RasterizerSampleCount {
        sample_count: u32,

        spec_constant: bool,
    },

    RootConstantInlineUniformBlock {
        desc_set: u32,

        binding: u32,

        enable: bool,
    },

    BindlessCbvSsboEmulation {
        enable: bool,
    },

    PhysicalStorageBuffer {
        enable: bool,
    },

    SbtDescriptorSizeLog2 {
        size_log2_srv_uav_cbv: u32,

        size_log2_sampler: u32,
    },

    SsboAlignment {
        alignment: u32,
    },

    TypedUavReadWithoutFormat {
        supported: bool,
    },

    ShaderSourceFile {
        name: CString,
    },

    BindlessTypedBufferOffsets {
        enable: bool,
    },

    BindlessOffsetBufferLayout {
        untyped_offset: u32,

        typed_offset: u32,

        stride: u32,
    },

    StorageInputOutput16Bit {
        supported: bool,
    },

    DescriptorQa {
        enabled: bool,

        version: u32,

        global_desc_set: u32,

        global_binding: u32,

        heap_desc_set: u32,

        heap_binding: u32,

        shader_hash: u64,
    },

    MinPrecisionNative16Bit {
        enabled: bool,
    },

    ShaderI8Dot {
        supported: bool,
    },

    ShaderRayTracingPrimitiveCulling {
        supported: bool,
    },

    InvariantPosition {
        enabled: bool,
    },

    ScalarBlockLayout {
        supported: bool,

        supports_per_component_robustness: bool,
    },

    BarycentricKhr {
        supported: bool,
    },

    RobustPhysicalCbvLoad {
        enabled: bool,
    },

    ArithmeticRelaxedPrecision {
        enabled: bool,
    },

    PhysicalAddressDescriptorIndexing {
        element_stride: u32,

        element_offset: u32,
    },

    ForceSubgroupSize {
        forced_value: u32,

        wave_size_enable: bool,
    },

    DenormPreserveSupport {
        supports_float16_denorm_preserve: bool,

        supports_float64_denorm_preserve: bool,
    },

    StrictHelperLaneWaveOps {
        enable: bool,
    },

    SubgroupPartitionedNv {
        supported: bool,
    },

    DeadCodeEliminate {
        enabled: bool,
    },

    PreciseControl {
        force_precise: bool,

        propagate_precise: bool,
    },

    SampleGradOptimizationControl {
        enabled: bool,

        assume_uniform_scale: bool,
    },

    OpacityMicromap {
        trace_ray_enabled: bool,

        ray_query_force_omm_execution_mode_in_legacy_sm: bool,
    },

    BranchControl {
        use_shader_metadata: bool,

        force_unroll: bool,

        force_loop: bool,

        force_flatten: bool,

        force_branch: bool,
    },

    SubgroupProperties {
        minimum_size: u32,

        maximum_size: u32,
    },

    DescriptorHeapRobustness {
        enabled: bool,
    },

    ComputeShaderDerivativesNv {
        supported: bool,
    },

    QuadControlReconvergence {
        supports_quad_control: bool,

        supports_maximal_reconvergence: bool,

        force_maximal_reconvergence: bool,
    },

    RawAccessChainsNv {
        supported: bool,
    },

    DriverVersion {
        driver_id: u32,

        driver_version: u32,
    },

    ComputeShaderDerivatives {
        supports_nv: bool,

        supports_khr: bool,
    },

    InstructionInstrumentation {
        enabled: bool,

        version: u32,

        control_desc_set: u32,

        control_binding: u32,

        payload_desc_set: u32,

        payload_binding: u32,

        shader_hash: u64,

        kind: InstructionInstrumentationType,
    },

    ShaderQuirk {
        quirk: ShaderQuirk,
    },

    ExtendedRobustness {
        robust_group_shared: bool,

        robust_alloca: bool,

        robust_constant_lut: bool,
    },

    MaxTessFactor {
        max_tess_factor: u32,
    },

    VulkanMemoryModel {
        enabled: bool,
    },

    Float8Support {
        wmma_fp8: bool,

        nv_cooperative_matrix2_conversions: bool,
    },

    Nvapi {
        enabled: bool,

        register_index: u32,

        register_space: u32,
    },

    ExtendedNonSemantic {
        enabled: bool,
    },

    MixedFloatDotProduct {
        fp16_fp16_fp32: bool,
    },

    ComputeShaderDerivativesQuad {
        supports_quad: bool,
    },

    SsboAddressingBehavior {
        ssbo_wraps_32bit_offset_before_robustness: bool,

        raw_access_chain_wraps_32bit_offset_before_robustness: bool,
    },

    FloatControls2 {
        supported: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShaderQuirk {
    None,

    ForceDeviceMemoryBarriersThreadGroupCoherence,

    AssumeBrokenSub8x8CubeMips,

    RobustPhysicalCbvForwarding,

    MeshOutputsRobustness,

    AggressiveNonUniform,

    RobustPhysicalCbv,

    PromoteGroupToDeviceMemoryBarrier,

    GroupSharedAutoBarrier,

    FixupLoopHeaderUndefPhis,

    FixupRsqrtInfNan,

    IgnorePrimitiveShadingRate,

    RobustComputeQuadBroadcast,

    PreciseFma,

    ClampWaveSizeToThreadGroup32,

    NonSemanticSignalConcurrentWorkgroup,

    ForceNonUniform,
}

impl From<ShaderQuirk> for sys::dxil_spv_shader_quirk {
    fn from(value: ShaderQuirk) -> Self {
        match value {
            ShaderQuirk::None => sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_NONE,
            ShaderQuirk::ForceDeviceMemoryBarriersThreadGroupCoherence => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_FORCE_DEVICE_MEMORY_BARRIERS_THREAD_GROUP_COHERENCE
            }
            ShaderQuirk::AssumeBrokenSub8x8CubeMips => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_ASSUME_BROKEN_SUB_8x8_CUBE_MIPS
            }
            ShaderQuirk::RobustPhysicalCbvForwarding => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_ROBUST_PHYSICAL_CBV_FORWARDING
            }
            ShaderQuirk::MeshOutputsRobustness => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_MESH_OUTPUTS_ROBUSTNESS
            }
            ShaderQuirk::AggressiveNonUniform => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_AGGRESSIVE_NONUNIFORM
            }
            ShaderQuirk::RobustPhysicalCbv => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_ROBUST_PHYSICAL_CBV
            }
            ShaderQuirk::PromoteGroupToDeviceMemoryBarrier => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_PROMOTE_GROUP_TO_DEVICE_MEMORY_BARRIER
            }
            ShaderQuirk::GroupSharedAutoBarrier => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_GROUP_SHARED_AUTO_BARRIER
            }
            ShaderQuirk::FixupLoopHeaderUndefPhis => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_FIXUP_LOOP_HEADER_UNDEF_PHIS
            }
            ShaderQuirk::FixupRsqrtInfNan => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_FIXUP_RSQRT_INF_NAN
            }
            ShaderQuirk::IgnorePrimitiveShadingRate => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_IGNORE_PRIMITIVE_SHADING_RATE
            }
            ShaderQuirk::RobustComputeQuadBroadcast => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_ROBUST_COMPUTE_QUAD_BROADCAST
            }
            ShaderQuirk::PreciseFma => sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_PRECISE_FMA,
            ShaderQuirk::ClampWaveSizeToThreadGroup32 => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_CLAMP_WAVE_SIZE_TO_THREAD_GROUP_32
            }
            ShaderQuirk::NonSemanticSignalConcurrentWorkgroup => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_NON_SEMANTIC_SIGNAL_CONCURRENT_WORKGROUP
            }
            ShaderQuirk::ForceNonUniform => {
                sys::dxil_spv_shader_quirk_DXIL_SPV_SHADER_QUIRK_FORCE_NONUNIFORM
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InstructionInstrumentationType {
    FullNanInf,

    ExternallyVisibleWriteNanInf,

    FlushNanToZero,

    ExpectAssume,

    BufferSynchronizationValidation,
}

impl From<InstructionInstrumentationType> for sys::dxil_spv_instruction_instrumentation_type {
    fn from(value: InstructionInstrumentationType) -> Self {
        match value {
            InstructionInstrumentationType::FullNanInf => {
                sys::dxil_spv_instruction_instrumentation_type_DXIL_SPV_INSTRUCTION_INSTRUMENTATION_TYPE_FULL_NAN_INF
            }
            InstructionInstrumentationType::ExternallyVisibleWriteNanInf => {
                sys::dxil_spv_instruction_instrumentation_type_DXIL_SPV_INSTRUCTION_INSTRUMENTATION_TYPE_EXTERNALLY_VISIBLE_WRITE_NAN_INF
            }
            InstructionInstrumentationType::FlushNanToZero => {
                sys::dxil_spv_instruction_instrumentation_type_DXIL_SPV_INSTRUCTION_INSTRUMENTATION_TYPE_FLUSH_NAN_TO_ZERO
            }
            InstructionInstrumentationType::ExpectAssume => {
                sys::dxil_spv_instruction_instrumentation_type_DXIL_SPV_INSTRUCTION_INSTRUMENTATION_TYPE_EXPECT_ASSUME
            }
            InstructionInstrumentationType::BufferSynchronizationValidation => {
                sys::dxil_spv_instruction_instrumentation_type_DXIL_SPV_INSTRUCTION_INSTRUMENTATION_TYPE_BUFFER_SYNCHRONIZATION_VALIDATION
            }
        }
    }
}

impl ConverterOption {
    pub fn kind(&self) -> sys::dxil_spv_option {
        match self {
            Self::ShaderDemoteToHelper { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_SHADER_DEMOTE_TO_HELPER
            }
            Self::DualSourceBlending { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_DUAL_SOURCE_BLENDING
            }
            Self::OutputSwizzle { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_OUTPUT_SWIZZLE,
            Self::RasterizerSampleCount { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_RASTERIZER_SAMPLE_COUNT
            }
            Self::RootConstantInlineUniformBlock { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_ROOT_CONSTANT_INLINE_UNIFORM_BLOCK
            }
            Self::BindlessCbvSsboEmulation { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_BINDLESS_CBV_SSBO_EMULATION
            }
            Self::PhysicalStorageBuffer { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_PHYSICAL_STORAGE_BUFFER
            }
            Self::SbtDescriptorSizeLog2 { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_SBT_DESCRIPTOR_SIZE_LOG2
            }
            Self::SsboAlignment { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_SSBO_ALIGNMENT,
            Self::TypedUavReadWithoutFormat { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_TYPED_UAV_READ_WITHOUT_FORMAT
            }
            Self::ShaderSourceFile { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_SHADER_SOURCE_FILE
            }
            Self::BindlessTypedBufferOffsets { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_BINDLESS_TYPED_BUFFER_OFFSETS
            }
            Self::BindlessOffsetBufferLayout { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_BINDLESS_OFFSET_BUFFER_LAYOUT
            }
            Self::StorageInputOutput16Bit { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_STORAGE_INPUT_OUTPUT_16BIT
            }
            Self::DescriptorQa { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_DESCRIPTOR_QA,
            Self::MinPrecisionNative16Bit { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_MIN_PRECISION_NATIVE_16BIT
            }
            Self::ShaderI8Dot { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_SHADER_I8_DOT,
            Self::ShaderRayTracingPrimitiveCulling { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_SHADER_RAY_TRACING_PRIMITIVE_CULLING
            }
            Self::InvariantPosition { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_INVARIANT_POSITION
            }
            Self::ScalarBlockLayout { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_SCALAR_BLOCK_LAYOUT
            }
            Self::BarycentricKhr { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_BARYCENTRIC_KHR,
            Self::RobustPhysicalCbvLoad { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_ROBUST_PHYSICAL_CBV_LOAD
            }
            Self::ArithmeticRelaxedPrecision { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_ARITHMETIC_RELAXED_PRECISION
            }
            Self::PhysicalAddressDescriptorIndexing { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_PHYSICAL_ADDRESS_DESCRIPTOR_INDEXING
            }
            Self::ForceSubgroupSize { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_FORCE_SUBGROUP_SIZE
            }
            Self::DenormPreserveSupport { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_DENORM_PRESERVE_SUPPORT
            }
            Self::StrictHelperLaneWaveOps { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_STRICT_HELPER_LANE_WAVE_OPS
            }
            Self::SubgroupPartitionedNv { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_SUBGROUP_PARTITIONED_NV
            }
            Self::DeadCodeEliminate { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_DEAD_CODE_ELIMINATE
            }
            Self::PreciseControl { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_PRECISE_CONTROL,
            Self::SampleGradOptimizationControl { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_SAMPLE_GRAD_OPTIMIZATION_CONTROL
            }
            Self::OpacityMicromap { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_OPACITY_MICROMAP,
            Self::BranchControl { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_BRANCH_CONTROL,
            Self::SubgroupProperties { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_SUBGROUP_PROPERTIES
            }
            Self::DescriptorHeapRobustness { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_DESCRIPTOR_HEAP_ROBUSTNESS
            }
            Self::ComputeShaderDerivativesNv { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_COMPUTE_SHADER_DERIVATIVES_NV
            }
            Self::QuadControlReconvergence { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_QUAD_CONTROL_RECONVERGENCE
            }
            Self::RawAccessChainsNv { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_RAW_ACCESS_CHAINS_NV
            }
            Self::DriverVersion { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_DRIVER_VERSION,
            Self::ComputeShaderDerivatives { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_COMPUTE_SHADER_DERIVATIVES
            }
            Self::InstructionInstrumentation { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_INSTRUCTION_INSTRUMENTATION
            }
            Self::ShaderQuirk { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_SHADER_QUIRK,
            Self::ExtendedRobustness { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_EXTENDED_ROBUSTNESS
            }
            Self::MaxTessFactor { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_MAX_TESS_FACTOR,
            Self::VulkanMemoryModel { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_VULKAN_MEMORY_MODEL
            }
            Self::Float8Support { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_FLOAT8_SUPPORT,
            Self::Nvapi { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_NVAPI,
            Self::ExtendedNonSemantic { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_EXTENDED_NON_SEMANTIC
            }
            Self::MixedFloatDotProduct { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_MIXED_FLOAT_DOT_PRODUCT
            }
            Self::ComputeShaderDerivativesQuad { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_COMPUTE_SHADER_DERIVATIVES_QUAD
            }
            Self::SsboAddressingBehavior { .. } => {
                sys::dxil_spv_option_DXIL_SPV_OPTION_SSBO_ADDRESSING_BEHAVIOR
            }
            Self::FloatControls2 { .. } => sys::dxil_spv_option_DXIL_SPV_OPTION_FLOAT_CONTROLS_2,
        }
    }

    pub fn is_supported(&self) -> bool {
        let raw = self.kind();
        unsafe { sys::dxil_spv_converter_supports_option(raw) == 1 }
    }

    pub(crate) fn to_raw(&self) -> (sys::dxil_spv_option_base, RawOptionData) {
        let kind = self.kind();
        let base = sys::dxil_spv_option_base { type_: kind };
        match self {
            Self::ShaderDemoteToHelper { supported } => {
                let raw = sys::dxil_spv_option_shader_demote_to_helper {
                    base,
                    supported: bool_to_dxil(*supported),
                };
                (raw.base, RawOptionData::ShaderDemoteToHelper(raw))
            }
            Self::DualSourceBlending { enabled } => {
                let raw = sys::dxil_spv_option_dual_source_blending {
                    base,
                    enabled: bool_to_dxil(*enabled),
                };
                (raw.base, RawOptionData::DualSourceBlending(raw))
            }
            Self::OutputSwizzle { swizzles } => {
                let raw = sys::dxil_spv_option_output_swizzle {
                    base,
                    swizzles: swizzles.as_ptr(),
                    swizzle_count: swizzles.len() as c_uint,
                };
                (
                    raw.base,
                    RawOptionData::OutputSwizzle(raw, swizzles.clone()),
                )
            }
            Self::RasterizerSampleCount {
                sample_count,
                spec_constant,
            } => {
                let raw = sys::dxil_spv_option_rasterizer_sample_count {
                    base,
                    sample_count: *sample_count,
                    spec_constant: bool_to_dxil(*spec_constant),
                };
                (raw.base, RawOptionData::RasterizerSampleCount(raw))
            }
            Self::RootConstantInlineUniformBlock {
                desc_set,
                binding,
                enable,
            } => {
                let raw = sys::dxil_spv_option_root_constant_inline_uniform_block {
                    base,
                    desc_set: *desc_set,
                    binding: *binding,
                    enable: bool_to_dxil(*enable),
                };
                (raw.base, RawOptionData::RootConstantInlineUniformBlock(raw))
            }
            Self::BindlessCbvSsboEmulation { enable } => {
                let raw = sys::dxil_spv_option_bindless_cbv_ssbo_emulation {
                    base,
                    enable: bool_to_dxil(*enable),
                };
                (raw.base, RawOptionData::BindlessCbvSsboEmulation(raw))
            }
            Self::PhysicalStorageBuffer { enable } => {
                let raw = sys::dxil_spv_option_physical_storage_buffer {
                    base,
                    enable: bool_to_dxil(*enable),
                };
                (raw.base, RawOptionData::PhysicalStorageBuffer(raw))
            }
            Self::SbtDescriptorSizeLog2 {
                size_log2_srv_uav_cbv,
                size_log2_sampler,
            } => {
                let raw = sys::dxil_spv_option_sbt_descriptor_size_log2 {
                    base,
                    size_log2_srv_uav_cbv: *size_log2_srv_uav_cbv,
                    size_log2_sampler: *size_log2_sampler,
                };
                (raw.base, RawOptionData::SbtDescriptorSizeLog2(raw))
            }
            Self::SsboAlignment { alignment } => {
                let raw = sys::dxil_spv_option_ssbo_alignment {
                    base,
                    alignment: *alignment,
                };
                (raw.base, RawOptionData::SsboAlignment(raw))
            }
            Self::TypedUavReadWithoutFormat { supported } => {
                let raw = sys::dxil_spv_option_typed_uav_read_without_format {
                    base,
                    supported: bool_to_dxil(*supported),
                };
                (raw.base, RawOptionData::TypedUavReadWithoutFormat(raw))
            }
            Self::ShaderSourceFile { name } => {
                let raw = sys::dxil_spv_option_shader_source_file {
                    base,
                    name: name.as_ptr(),
                };
                (raw.base, RawOptionData::ShaderSourceFile(raw, name.clone()))
            }
            Self::BindlessTypedBufferOffsets { enable } => {
                let raw = sys::dxil_spv_option_bindless_typed_buffer_offsets {
                    base,
                    enable: bool_to_dxil(*enable),
                };
                (raw.base, RawOptionData::BindlessTypedBufferOffsets(raw))
            }
            Self::BindlessOffsetBufferLayout {
                untyped_offset,
                typed_offset,
                stride,
            } => {
                let raw = sys::dxil_spv_option_bindless_offset_buffer_layout {
                    base,
                    untyped_offset: *untyped_offset,
                    typed_offset: *typed_offset,
                    stride: *stride,
                };
                (raw.base, RawOptionData::BindlessOffsetBufferLayout(raw))
            }
            Self::StorageInputOutput16Bit { supported } => {
                let raw = sys::dxil_spv_option_storage_input_output_16bit {
                    base,
                    supported: bool_to_dxil(*supported),
                };
                (raw.base, RawOptionData::StorageInputOutput16Bit(raw))
            }
            Self::DescriptorQa {
                enabled,
                version,
                global_desc_set,
                global_binding,
                heap_desc_set,
                heap_binding,
                shader_hash,
            } => {
                let raw = sys::dxil_spv_option_descriptor_qa {
                    base,
                    enabled: bool_to_dxil(*enabled),
                    version: *version,
                    global_desc_set: *global_desc_set,
                    global_binding: *global_binding,
                    heap_desc_set: *heap_desc_set,
                    heap_binding: *heap_binding,
                    shader_hash: *shader_hash,
                };
                (raw.base, RawOptionData::DescriptorQa(raw))
            }
            Self::MinPrecisionNative16Bit { enabled } => {
                let raw = sys::dxil_spv_option_min_precision_native_16bit {
                    base,
                    enabled: bool_to_dxil(*enabled),
                };
                (raw.base, RawOptionData::MinPrecisionNative16Bit(raw))
            }
            Self::ShaderI8Dot { supported } => {
                let raw = sys::dxil_spv_option_shader_i8_dot {
                    base,
                    supported: bool_to_dxil(*supported),
                };
                (raw.base, RawOptionData::ShaderI8Dot(raw))
            }
            Self::ShaderRayTracingPrimitiveCulling { supported } => {
                let raw = sys::dxil_spv_option_shader_ray_tracing_primitive_culling {
                    base,
                    supported: bool_to_dxil(*supported),
                };
                (
                    raw.base,
                    RawOptionData::ShaderRayTracingPrimitiveCulling(raw),
                )
            }
            Self::InvariantPosition { enabled } => {
                let raw = sys::dxil_spv_option_invariant_position {
                    base,
                    enabled: bool_to_dxil(*enabled),
                };
                (raw.base, RawOptionData::InvariantPosition(raw))
            }
            Self::ScalarBlockLayout {
                supported,
                supports_per_component_robustness,
            } => {
                let raw = sys::dxil_spv_option_scalar_block_layout {
                    base,
                    supported: bool_to_dxil(*supported),
                    supports_per_component_robustness: bool_to_dxil(
                        *supports_per_component_robustness,
                    ),
                };
                (raw.base, RawOptionData::ScalarBlockLayout(raw))
            }
            Self::BarycentricKhr { supported } => {
                let raw = sys::dxil_spv_option_barycentric_khr {
                    base,
                    supported: bool_to_dxil(*supported),
                };
                (raw.base, RawOptionData::BarycentricKhr(raw))
            }
            Self::RobustPhysicalCbvLoad { enabled } => {
                let raw = sys::dxil_spv_option_robust_physical_cbv_load {
                    base,
                    enabled: bool_to_dxil(*enabled),
                };
                (raw.base, RawOptionData::RobustPhysicalCbvLoad(raw))
            }
            Self::ArithmeticRelaxedPrecision { enabled } => {
                let raw = sys::dxil_spv_option_arithmetic_relaxed_precision {
                    base,
                    enabled: bool_to_dxil(*enabled),
                };
                (raw.base, RawOptionData::ArithmeticRelaxedPrecision(raw))
            }
            Self::PhysicalAddressDescriptorIndexing {
                element_stride,
                element_offset,
            } => {
                let raw = sys::dxil_spv_option_physical_address_descriptor_indexing {
                    base,
                    element_stride: *element_stride,
                    element_offset: *element_offset,
                };
                (
                    raw.base,
                    RawOptionData::PhysicalAddressDescriptorIndexing(raw),
                )
            }
            Self::ForceSubgroupSize {
                forced_value,
                wave_size_enable,
            } => {
                let raw = sys::dxil_spv_option_force_subgroup_size {
                    base,
                    forced_value: *forced_value,
                    wave_size_enable: bool_to_dxil(*wave_size_enable),
                };
                (raw.base, RawOptionData::ForceSubgroupSize(raw))
            }
            Self::DenormPreserveSupport {
                supports_float16_denorm_preserve,
                supports_float64_denorm_preserve,
            } => {
                let raw = sys::dxil_spv_option_denorm_preserve_support {
                    base,
                    supports_float16_denorm_preserve: bool_to_dxil(
                        *supports_float16_denorm_preserve,
                    ),
                    supports_float64_denorm_preserve: bool_to_dxil(
                        *supports_float64_denorm_preserve,
                    ),
                };
                (raw.base, RawOptionData::DenormPreserveSupport(raw))
            }
            Self::StrictHelperLaneWaveOps { enable } => {
                let raw = sys::dxil_spv_option_strict_helper_lane_wave_ops {
                    base,
                    enable: bool_to_dxil(*enable),
                };
                (raw.base, RawOptionData::StrictHelperLaneWaveOps(raw))
            }
            Self::SubgroupPartitionedNv { supported } => {
                let raw = sys::dxil_spv_option_subgroup_partitioned_nv {
                    base,
                    supported: bool_to_dxil(*supported),
                };
                (raw.base, RawOptionData::SubgroupPartitionedNv(raw))
            }
            Self::DeadCodeEliminate { enabled } => {
                let raw = sys::dxil_spv_option_dead_code_eliminate {
                    base,
                    enabled: bool_to_dxil(*enabled),
                };
                (raw.base, RawOptionData::DeadCodeEliminate(raw))
            }
            Self::PreciseControl {
                force_precise,
                propagate_precise,
            } => {
                let raw = sys::dxil_spv_option_precise_control {
                    base,
                    force_precise: bool_to_dxil(*force_precise),
                    propagate_precise: bool_to_dxil(*propagate_precise),
                };
                (raw.base, RawOptionData::PreciseControl(raw))
            }
            Self::SampleGradOptimizationControl {
                enabled,
                assume_uniform_scale,
            } => {
                let raw = sys::dxil_spv_option_sample_grad_optimization_control {
                    base,
                    enabled: bool_to_dxil(*enabled),
                    assume_uniform_scale: bool_to_dxil(*assume_uniform_scale),
                };
                (raw.base, RawOptionData::SampleGradOptimizationControl(raw))
            }
            Self::OpacityMicromap {
                trace_ray_enabled,
                ray_query_force_omm_execution_mode_in_legacy_sm,
            } => {
                let raw = sys::dxil_spv_option_opacity_micromap {
                    base,
                    trace_ray_enabled: bool_to_dxil(*trace_ray_enabled),
                    ray_query_force_omm_execution_mode_in_legacy_sm: bool_to_dxil(
                        *ray_query_force_omm_execution_mode_in_legacy_sm,
                    ),
                };
                (raw.base, RawOptionData::OpacityMicromap(raw))
            }
            Self::BranchControl {
                use_shader_metadata,
                force_unroll,
                force_loop,
                force_flatten,
                force_branch,
            } => {
                let raw = sys::dxil_spv_option_branch_control {
                    base,
                    use_shader_metadata: bool_to_dxil(*use_shader_metadata),
                    force_unroll: bool_to_dxil(*force_unroll),
                    force_loop: bool_to_dxil(*force_loop),
                    force_flatten: bool_to_dxil(*force_flatten),
                    force_branch: bool_to_dxil(*force_branch),
                };
                (raw.base, RawOptionData::BranchControl(raw))
            }
            Self::SubgroupProperties {
                minimum_size,
                maximum_size,
            } => {
                let raw = sys::dxil_spv_option_subgroup_properties {
                    base,
                    minimum_size: *minimum_size,
                    maximum_size: *maximum_size,
                };
                (raw.base, RawOptionData::SubgroupProperties(raw))
            }
            Self::DescriptorHeapRobustness { enabled } => {
                let raw = sys::dxil_spv_option_descriptor_heap_robustness {
                    base,
                    enabled: bool_to_dxil(*enabled),
                };
                (raw.base, RawOptionData::DescriptorHeapRobustness(raw))
            }
            Self::ComputeShaderDerivativesNv { supported } => {
                let raw = sys::dxil_spv_option_compute_shader_derivatives_nv {
                    base,
                    supported: bool_to_dxil(*supported),
                };
                (raw.base, RawOptionData::ComputeShaderDerivativesNv(raw))
            }
            Self::QuadControlReconvergence {
                supports_quad_control,
                supports_maximal_reconvergence,
                force_maximal_reconvergence,
            } => {
                let raw = sys::dxil_spv_option_quad_control_reconvergence {
                    base,
                    supports_quad_control: bool_to_dxil(*supports_quad_control),
                    supports_maximal_reconvergence: bool_to_dxil(*supports_maximal_reconvergence),
                    force_maximal_reconvergence: bool_to_dxil(*force_maximal_reconvergence),
                };
                (raw.base, RawOptionData::QuadControlReconvergence(raw))
            }
            Self::RawAccessChainsNv { supported } => {
                let raw = sys::dxil_spv_option_raw_access_chains_nv {
                    base,
                    supported: bool_to_dxil(*supported),
                };
                (raw.base, RawOptionData::RawAccessChainsNv(raw))
            }
            Self::DriverVersion {
                driver_id,
                driver_version,
            } => {
                let raw = sys::dxil_spv_option_driver_version {
                    base,
                    driver_id: *driver_id,
                    driver_version: *driver_version,
                };
                (raw.base, RawOptionData::DriverVersion(raw))
            }
            Self::ComputeShaderDerivatives {
                supports_nv,
                supports_khr,
            } => {
                let raw = sys::dxil_spv_option_compute_shader_derivatives {
                    base,
                    supports_nv: bool_to_dxil(*supports_nv),
                    supports_khr: bool_to_dxil(*supports_khr),
                };
                (raw.base, RawOptionData::ComputeShaderDerivatives(raw))
            }
            Self::InstructionInstrumentation {
                enabled,
                version,
                control_desc_set,
                control_binding,
                payload_desc_set,
                payload_binding,
                shader_hash,
                kind,
            } => {
                let raw = sys::dxil_spv_option_instruction_instrumentation {
                    base,
                    enabled: bool_to_dxil(*enabled),
                    version: *version,
                    control_desc_set: *control_desc_set,
                    control_binding: *control_binding,
                    payload_desc_set: *payload_desc_set,
                    payload_binding: *payload_binding,
                    shader_hash: *shader_hash,
                    type_: (*kind).into(),
                };
                (raw.base, RawOptionData::InstructionInstrumentation(raw))
            }
            Self::ShaderQuirk { quirk } => {
                let raw = sys::dxil_spv_option_shader_quirk {
                    base,
                    quirk: (*quirk).into(),
                };
                (raw.base, RawOptionData::ShaderQuirk(raw))
            }
            Self::ExtendedRobustness {
                robust_group_shared,
                robust_alloca,
                robust_constant_lut,
            } => {
                let raw = sys::dxil_spv_option_extended_robustness {
                    base,
                    robust_group_shared: bool_to_dxil(*robust_group_shared),
                    robust_alloca: bool_to_dxil(*robust_alloca),
                    robust_constant_lut: bool_to_dxil(*robust_constant_lut),
                };
                (raw.base, RawOptionData::ExtendedRobustness(raw))
            }
            Self::MaxTessFactor { max_tess_factor } => {
                let raw = sys::dxil_spv_option_max_tess_factor {
                    base,
                    max_tess_factor: *max_tess_factor,
                };
                (raw.base, RawOptionData::MaxTessFactor(raw))
            }
            Self::VulkanMemoryModel { enabled } => {
                let raw = sys::dxil_spv_option_vulkan_memory_model {
                    base,
                    enabled: bool_to_dxil(*enabled),
                };
                (raw.base, RawOptionData::VulkanMemoryModel(raw))
            }
            Self::Float8Support {
                wmma_fp8,
                nv_cooperative_matrix2_conversions,
            } => {
                let raw = sys::dxil_spv_option_float8_support {
                    base,
                    wmma_fp8: bool_to_dxil(*wmma_fp8),
                    nv_cooperative_matrix2_conversions: bool_to_dxil(
                        *nv_cooperative_matrix2_conversions,
                    ),
                };
                (raw.base, RawOptionData::Float8Support(raw))
            }
            Self::Nvapi {
                enabled,
                register_index,
                register_space,
            } => {
                let raw = sys::dxil_spv_option_nvapi {
                    base,
                    enabled: bool_to_dxil(*enabled),
                    register_index: *register_index,
                    register_space: *register_space,
                };
                (raw.base, RawOptionData::Nvapi(raw))
            }
            Self::ExtendedNonSemantic { enabled } => {
                let raw = sys::dxil_spv_option_extended_non_semantic {
                    base,
                    enabled: bool_to_dxil(*enabled),
                };
                (raw.base, RawOptionData::ExtendedNonSemantic(raw))
            }
            Self::MixedFloatDotProduct { fp16_fp16_fp32 } => {
                let raw = sys::dxil_spv_option_mixed_float_dot_product {
                    base,
                    fp16_fp16_fp32: bool_to_dxil(*fp16_fp16_fp32),
                    reserved: [0; 4],
                };
                (raw.base, RawOptionData::MixedFloatDotProduct(raw))
            }
            Self::ComputeShaderDerivativesQuad { supports_quad } => {
                let raw = sys::dxil_spv_option_compute_shader_derivatives_quad {
                    base,
                    supports_quad: bool_to_dxil(*supports_quad),
                };
                (raw.base, RawOptionData::ComputeShaderDerivativesQuad(raw))
            }
            Self::SsboAddressingBehavior {
                ssbo_wraps_32bit_offset_before_robustness,
                raw_access_chain_wraps_32bit_offset_before_robustness,
            } => {
                let raw = sys::dxil_spv_option_ssbo_addressing_behavior {
                    base,
                    ssbo_wraps_32bit_offset_before_robustness: bool_to_dxil(
                        *ssbo_wraps_32bit_offset_before_robustness,
                    ),
                    raw_access_chain_wraps_32bit_offset_before_robustness: bool_to_dxil(
                        *raw_access_chain_wraps_32bit_offset_before_robustness,
                    ),
                };
                (raw.base, RawOptionData::SsboAddressingBehavior(raw))
            }
            Self::FloatControls2 { supported } => {
                let raw = sys::dxil_spv_options_float_controls_2 {
                    base,
                    supported: bool_to_dxil(*supported),
                };
                (raw.base, RawOptionData::FloatControls2(raw))
            }
        }
    }
}

#[allow(dead_code)]
pub(crate) enum RawOptionData {
    ShaderDemoteToHelper(sys::dxil_spv_option_shader_demote_to_helper),
    DualSourceBlending(sys::dxil_spv_option_dual_source_blending),
    OutputSwizzle(sys::dxil_spv_option_output_swizzle, Vec<u32>),
    RasterizerSampleCount(sys::dxil_spv_option_rasterizer_sample_count),
    RootConstantInlineUniformBlock(sys::dxil_spv_option_root_constant_inline_uniform_block),
    BindlessCbvSsboEmulation(sys::dxil_spv_option_bindless_cbv_ssbo_emulation),
    PhysicalStorageBuffer(sys::dxil_spv_option_physical_storage_buffer),
    SbtDescriptorSizeLog2(sys::dxil_spv_option_sbt_descriptor_size_log2),
    SsboAlignment(sys::dxil_spv_option_ssbo_alignment),
    TypedUavReadWithoutFormat(sys::dxil_spv_option_typed_uav_read_without_format),
    ShaderSourceFile(sys::dxil_spv_option_shader_source_file, CString),
    BindlessTypedBufferOffsets(sys::dxil_spv_option_bindless_typed_buffer_offsets),
    BindlessOffsetBufferLayout(sys::dxil_spv_option_bindless_offset_buffer_layout),
    StorageInputOutput16Bit(sys::dxil_spv_option_storage_input_output_16bit),
    DescriptorQa(sys::dxil_spv_option_descriptor_qa),
    MinPrecisionNative16Bit(sys::dxil_spv_option_min_precision_native_16bit),
    ShaderI8Dot(sys::dxil_spv_option_shader_i8_dot),
    ShaderRayTracingPrimitiveCulling(sys::dxil_spv_option_shader_ray_tracing_primitive_culling),
    InvariantPosition(sys::dxil_spv_option_invariant_position),
    ScalarBlockLayout(sys::dxil_spv_option_scalar_block_layout),
    BarycentricKhr(sys::dxil_spv_option_barycentric_khr),
    RobustPhysicalCbvLoad(sys::dxil_spv_option_robust_physical_cbv_load),
    ArithmeticRelaxedPrecision(sys::dxil_spv_option_arithmetic_relaxed_precision),
    PhysicalAddressDescriptorIndexing(sys::dxil_spv_option_physical_address_descriptor_indexing),
    ForceSubgroupSize(sys::dxil_spv_option_force_subgroup_size),
    DenormPreserveSupport(sys::dxil_spv_option_denorm_preserve_support),
    StrictHelperLaneWaveOps(sys::dxil_spv_option_strict_helper_lane_wave_ops),
    SubgroupPartitionedNv(sys::dxil_spv_option_subgroup_partitioned_nv),
    DeadCodeEliminate(sys::dxil_spv_option_dead_code_eliminate),
    PreciseControl(sys::dxil_spv_option_precise_control),
    SampleGradOptimizationControl(sys::dxil_spv_option_sample_grad_optimization_control),
    OpacityMicromap(sys::dxil_spv_option_opacity_micromap),
    BranchControl(sys::dxil_spv_option_branch_control),
    SubgroupProperties(sys::dxil_spv_option_subgroup_properties),
    DescriptorHeapRobustness(sys::dxil_spv_option_descriptor_heap_robustness),
    ComputeShaderDerivativesNv(sys::dxil_spv_option_compute_shader_derivatives_nv),
    QuadControlReconvergence(sys::dxil_spv_option_quad_control_reconvergence),
    RawAccessChainsNv(sys::dxil_spv_option_raw_access_chains_nv),
    DriverVersion(sys::dxil_spv_option_driver_version),
    ComputeShaderDerivatives(sys::dxil_spv_option_compute_shader_derivatives),
    InstructionInstrumentation(sys::dxil_spv_option_instruction_instrumentation),
    ShaderQuirk(sys::dxil_spv_option_shader_quirk),
    ExtendedRobustness(sys::dxil_spv_option_extended_robustness),
    MaxTessFactor(sys::dxil_spv_option_max_tess_factor),
    VulkanMemoryModel(sys::dxil_spv_option_vulkan_memory_model),
    Float8Support(sys::dxil_spv_option_float8_support),
    Nvapi(sys::dxil_spv_option_nvapi),
    ExtendedNonSemantic(sys::dxil_spv_option_extended_non_semantic),
    MixedFloatDotProduct(sys::dxil_spv_option_mixed_float_dot_product),
    ComputeShaderDerivativesQuad(sys::dxil_spv_option_compute_shader_derivatives_quad),
    SsboAddressingBehavior(sys::dxil_spv_option_ssbo_addressing_behavior),
    FloatControls2(sys::dxil_spv_options_float_controls_2),
}

impl RawOptionData {
    pub(crate) fn as_base(&self) -> &sys::dxil_spv_option_base {
        match self {
            Self::ShaderDemoteToHelper(s) => &s.base,
            Self::DualSourceBlending(s) => &s.base,
            Self::OutputSwizzle(s, _) => &s.base,
            Self::RasterizerSampleCount(s) => &s.base,
            Self::RootConstantInlineUniformBlock(s) => &s.base,
            Self::BindlessCbvSsboEmulation(s) => &s.base,
            Self::PhysicalStorageBuffer(s) => &s.base,
            Self::SbtDescriptorSizeLog2(s) => &s.base,
            Self::SsboAlignment(s) => &s.base,
            Self::TypedUavReadWithoutFormat(s) => &s.base,
            Self::ShaderSourceFile(s, _) => &s.base,
            Self::BindlessTypedBufferOffsets(s) => &s.base,
            Self::BindlessOffsetBufferLayout(s) => &s.base,
            Self::StorageInputOutput16Bit(s) => &s.base,
            Self::DescriptorQa(s) => &s.base,
            Self::MinPrecisionNative16Bit(s) => &s.base,
            Self::ShaderI8Dot(s) => &s.base,
            Self::ShaderRayTracingPrimitiveCulling(s) => &s.base,
            Self::InvariantPosition(s) => &s.base,
            Self::ScalarBlockLayout(s) => &s.base,
            Self::BarycentricKhr(s) => &s.base,
            Self::RobustPhysicalCbvLoad(s) => &s.base,
            Self::ArithmeticRelaxedPrecision(s) => &s.base,
            Self::PhysicalAddressDescriptorIndexing(s) => &s.base,
            Self::ForceSubgroupSize(s) => &s.base,
            Self::DenormPreserveSupport(s) => &s.base,
            Self::StrictHelperLaneWaveOps(s) => &s.base,
            Self::SubgroupPartitionedNv(s) => &s.base,
            Self::DeadCodeEliminate(s) => &s.base,
            Self::PreciseControl(s) => &s.base,
            Self::SampleGradOptimizationControl(s) => &s.base,
            Self::OpacityMicromap(s) => &s.base,
            Self::BranchControl(s) => &s.base,
            Self::SubgroupProperties(s) => &s.base,
            Self::DescriptorHeapRobustness(s) => &s.base,
            Self::ComputeShaderDerivativesNv(s) => &s.base,
            Self::QuadControlReconvergence(s) => &s.base,
            Self::RawAccessChainsNv(s) => &s.base,
            Self::DriverVersion(s) => &s.base,
            Self::ComputeShaderDerivatives(s) => &s.base,
            Self::InstructionInstrumentation(s) => &s.base,
            Self::ShaderQuirk(s) => &s.base,
            Self::ExtendedRobustness(s) => &s.base,
            Self::MaxTessFactor(s) => &s.base,
            Self::VulkanMemoryModel(s) => &s.base,
            Self::Float8Support(s) => &s.base,
            Self::Nvapi(s) => &s.base,
            Self::ExtendedNonSemantic(s) => &s.base,
            Self::MixedFloatDotProduct(s) => &s.base,
            Self::ComputeShaderDerivativesQuad(s) => &s.base,
            Self::SsboAddressingBehavior(s) => &s.base,
            Self::FloatControls2(s) => &s.base,
        }
    }
}

fn bool_to_dxil(b: bool) -> sys::dxil_spv_bool {
    if b { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn option_kind_round_trip() {
        let opt = ConverterOption::ShaderDemoteToHelper { supported: true };
        assert_eq!(
            opt.kind(),
            sys::dxil_spv_option_DXIL_SPV_OPTION_SHADER_DEMOTE_TO_HELPER
        );

        let opt = ConverterOption::DualSourceBlending { enabled: false };
        assert_eq!(
            opt.kind(),
            sys::dxil_spv_option_DXIL_SPV_OPTION_DUAL_SOURCE_BLENDING
        );

        let opt = ConverterOption::SsboAlignment { alignment: 16 };
        assert_eq!(
            opt.kind(),
            sys::dxil_spv_option_DXIL_SPV_OPTION_SSBO_ALIGNMENT
        );
    }

    #[test]
    fn supports_option_matches_linked_library() {
        let opt = ConverterOption::ShaderDemoteToHelper { supported: true };
        assert!(opt.is_supported());
    }

    #[test]
    fn option_layout_sanity() {
        let opt = ConverterOption::ShaderDemoteToHelper { supported: true };
        let (_base, data) = opt.to_raw();
        let base = data.as_base();
        assert_eq!(
            base.type_,
            sys::dxil_spv_option_DXIL_SPV_OPTION_SHADER_DEMOTE_TO_HELPER
        );
    }
}
