use crate::stage::ShaderStage;
use dxil_spirv_sys as sys;
use std::ffi::CStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceKind {
    Invalid,

    Texture1D,

    Texture2D,

    Texture2DMs,

    Texture3D,

    TextureCube,

    Texture1DArray,

    Texture2DArray,

    Texture2DMsArray,

    TextureCubeArray,

    TypedBuffer,

    RawBuffer,

    StructuredBuffer,

    ConstantBuffer,

    Sampler,

    TBuffer,

    RtAccelerationStructure,

    FeedbackTexture2D,

    FeedbackTexture2DArray,
}

impl From<sys::dxil_spv_resource_kind> for ResourceKind {
    fn from(value: sys::dxil_spv_resource_kind) -> Self {
        match value {
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_TEXTURE_1D => Self::Texture1D,
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_TEXTURE_2D => Self::Texture2D,
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_TEXTURE_2DMS => Self::Texture2DMs,
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_TEXTURE_3D => Self::Texture3D,
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_TEXTURE_CUBE => Self::TextureCube,
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_TEXTURE_1D_ARRAY => {
                Self::Texture1DArray
            }
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_TEXTURE_2D_ARRAY => {
                Self::Texture2DArray
            }
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_TEXTURE_2D_MS_ARRAY => {
                Self::Texture2DMsArray
            }
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_TEXTURE_CUBE_ARRAY => {
                Self::TextureCubeArray
            }
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_TYPED_BUFFER => Self::TypedBuffer,
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_RAW_BUFFER => Self::RawBuffer,
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_STRUCTURED_BUFFER => {
                Self::StructuredBuffer
            }
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_CONSTANT_BUFFER => {
                Self::ConstantBuffer
            }
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_SAMPLER => Self::Sampler,
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_TBUFFER => Self::TBuffer,
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_RT_ACCELERATION_STRUCTURE => {
                Self::RtAccelerationStructure
            }
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_FEEDBACK_TEXTURE_2D => {
                Self::FeedbackTexture2D
            }
            sys::dxil_spv_resource_kind_DXIL_SPV_RESOURCE_KIND_FEEDBACK_TEXTURE_2D_ARRAY => {
                Self::FeedbackTexture2DArray
            }
            _ => Self::Invalid,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VulkanDescriptorType {
    Identity,

    Ssbo,

    TexelBuffer,

    BufferDeviceAddress,

    Ubo,

    InputAttachment,
}

impl From<VulkanDescriptorType> for sys::dxil_spv_vulkan_descriptor_type {
    fn from(value: VulkanDescriptorType) -> Self {
        match value {
            VulkanDescriptorType::Identity => sys::dxil_spv_vulkan_descriptor_type_DXIL_SPV_VULKAN_DESCRIPTOR_TYPE_IDENTITY,
            VulkanDescriptorType::Ssbo => sys::dxil_spv_vulkan_descriptor_type_DXIL_SPV_VULKAN_DESCRIPTOR_TYPE_SSBO,
            VulkanDescriptorType::TexelBuffer => sys::dxil_spv_vulkan_descriptor_type_DXIL_SPV_VULKAN_DESCRIPTOR_TYPE_TEXEL_BUFFER,
            VulkanDescriptorType::BufferDeviceAddress => sys::dxil_spv_vulkan_descriptor_type_DXIL_SPV_VULKAN_DESCRIPTOR_TYPE_BUFFER_DEVICE_ADDRESS,
            VulkanDescriptorType::Ubo => sys::dxil_spv_vulkan_descriptor_type_DXIL_SPV_VULKAN_DESCRIPTOR_TYPE_UBO,
            VulkanDescriptorType::InputAttachment => sys::dxil_spv_vulkan_descriptor_type_DXIL_SPV_VULKAN_DESCRIPTOR_TYPE_INPUT_ATTACHMENT,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct D3dBinding {
    pub stage: ShaderStage,

    pub kind: ResourceKind,

    pub resource_index: u32,

    pub register_space: u32,

    pub register_index: u32,

    pub range_size: u32,

    pub alignment: u32,
}

impl From<&sys::dxil_spv_d3d_binding> for D3dBinding {
    fn from(raw: &sys::dxil_spv_d3d_binding) -> Self {
        Self {
            stage: ShaderStage::from(raw.stage),
            kind: ResourceKind::from(raw.kind),
            resource_index: raw.resource_index,
            register_space: raw.register_space,
            register_index: raw.register_index,
            range_size: raw.range_size,
            alignment: raw.alignment,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UavD3dBinding {
    pub binding: D3dBinding,

    pub has_counter: bool,
}

impl From<&sys::dxil_spv_uav_d3d_binding> for UavD3dBinding {
    fn from(raw: &sys::dxil_spv_uav_d3d_binding) -> Self {
        Self {
            binding: D3dBinding::from(&raw.d3d_binding),
            has_counter: raw.has_counter != 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VulkanBinding {
    pub set: u32,

    pub binding: u32,

    pub root_constant_index: u32,

    pub bindless: Bindless,

    pub descriptor_type: VulkanDescriptorType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bindless {
    pub heap_root_offset: u32,

    pub use_heap: bool,
}

impl From<VulkanBinding> for sys::dxil_spv_vulkan_binding {
    #[allow(clippy::field_reassign_with_default)]
    fn from(value: VulkanBinding) -> Self {
        let mut raw = sys::dxil_spv_vulkan_binding::default();
        raw.set = value.set;
        raw.binding = value.binding;
        raw.bindless.heap_root_offset = value.bindless.heap_root_offset;
        raw.bindless.use_heap = if value.bindless.use_heap { 1 } else { 0 };
        raw.descriptor_type = value.descriptor_type.into();
        raw.__bindgen_anon_1.root_constant_index = value.root_constant_index;
        raw
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SrvVulkanBinding {
    pub buffer_binding: VulkanBinding,

    pub offset_binding: VulkanBinding,
}

impl From<SrvVulkanBinding> for sys::dxil_spv_srv_vulkan_binding {
    fn from(value: SrvVulkanBinding) -> Self {
        Self {
            buffer_binding: value.buffer_binding.into(),
            offset_binding: value.offset_binding.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UavVulkanBinding {
    pub buffer_binding: VulkanBinding,

    pub counter_binding: VulkanBinding,

    pub offset_binding: VulkanBinding,
}

impl From<UavVulkanBinding> for sys::dxil_spv_uav_vulkan_binding {
    fn from(value: UavVulkanBinding) -> Self {
        Self {
            buffer_binding: value.buffer_binding.into(),
            counter_binding: value.counter_binding.into(),
            offset_binding: value.offset_binding.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CbvVulkanBinding {
    Uniform(VulkanBinding),

    PushConstant { offset_in_words: u32 },
}

impl From<CbvVulkanBinding> for sys::dxil_spv_cbv_vulkan_binding {
    fn from(value: CbvVulkanBinding) -> Self {
        let mut raw = sys::dxil_spv_cbv_vulkan_binding::default();
        match value {
            CbvVulkanBinding::Uniform(b) => {
                raw.vulkan.uniform_binding = b.into();
                raw.push_constant = 0;
            }
            CbvVulkanBinding::PushConstant { offset_in_words } => {
                raw.vulkan.push_constant.offset_in_words = offset_in_words;
                raw.push_constant = 1;
            }
        }
        raw
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct D3dVertexInput {
    pub semantic: String,

    pub semantic_index: u32,

    pub start_row: u32,

    pub rows: u32,
}

impl From<&sys::dxil_spv_d3d_vertex_input> for D3dVertexInput {
    fn from(raw: &sys::dxil_spv_d3d_vertex_input) -> Self {
        let semantic = if raw.semantic.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(raw.semantic) }
                .to_string_lossy()
                .into_owned()
        };
        Self {
            semantic,
            semantic_index: raw.semantic_index,
            start_row: raw.start_row,
            rows: raw.rows,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VulkanVertexInput {
    pub location: u32,
}

impl From<VulkanVertexInput> for sys::dxil_spv_vulkan_vertex_input {
    fn from(value: VulkanVertexInput) -> Self {
        Self {
            location: value.location,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct D3dStreamOutput {
    pub semantic: String,

    pub semantic_index: u32,
}

impl From<&sys::dxil_spv_d3d_stream_output> for D3dStreamOutput {
    fn from(raw: &sys::dxil_spv_d3d_stream_output) -> Self {
        let semantic = if raw.semantic.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(raw.semantic) }
                .to_string_lossy()
                .into_owned()
        };
        Self {
            semantic,
            semantic_index: raw.semantic_index,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VulkanStreamOutput {
    pub offset: u32,

    pub stride: u32,

    pub buffer_index: u32,

    pub enable: bool,
}

impl From<VulkanStreamOutput> for sys::dxil_spv_vulkan_stream_output {
    fn from(value: VulkanStreamOutput) -> Self {
        Self {
            offset: value.offset,
            stride: value.stride,
            buffer_index: value.buffer_index,
            enable: if value.enable { 1 } else { 0 },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct D3dShaderStageIo {
    pub semantic: String,

    pub semantic_index: u32,

    pub start_row: u32,

    pub rows: u32,
}

impl From<&sys::dxil_spv_d3d_shader_stage_io> for D3dShaderStageIo {
    fn from(raw: &sys::dxil_spv_d3d_shader_stage_io) -> Self {
        let semantic = if raw.semantic.is_null() {
            String::new()
        } else {
            unsafe { CStr::from_ptr(raw.semantic) }
                .to_string_lossy()
                .into_owned()
        };
        Self {
            semantic,
            semantic_index: raw.semantic_index,
            start_row: raw.start_row,
            rows: raw.rows,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VulkanShaderStageIo {
    pub location: u32,

    pub component: u32,

    pub flags: VulkanShaderStageIoFlags,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VulkanShaderStageIoFlags {
    None,

    PerPrimitive,
}

impl From<VulkanShaderStageIo> for sys::dxil_spv_vulkan_shader_stage_io {
    fn from(value: VulkanShaderStageIo) -> Self {
        let flags = match value.flags {
            VulkanShaderStageIoFlags::None => {
                sys::dxil_spv_vulkan_shader_stage_io_flags_DXIL_SPV_SHADER_STAGE_IO_NONE
            }
            VulkanShaderStageIoFlags::PerPrimitive => {
                sys::dxil_spv_vulkan_shader_stage_io_flags_DXIL_SPV_SHADER_STAGE_IO_PER_PRIMITIVE
            }
        };
        Self {
            location: value.location,
            component: value.component,
            flags: flags as _,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceClass {
    Srv,

    Uav,

    Cbv,

    Sampler,
}

impl From<ResourceClass> for sys::dxil_spv_resource_class {
    fn from(value: ResourceClass) -> Self {
        match value {
            ResourceClass::Srv => sys::dxil_spv_resource_class_DXIL_SPV_RESOURCE_CLASS_SRV,
            ResourceClass::Uav => sys::dxil_spv_resource_class_DXIL_SPV_RESOURCE_CLASS_UAV,
            ResourceClass::Cbv => sys::dxil_spv_resource_class_DXIL_SPV_RESOURCE_CLASS_CBV,
            ResourceClass::Sampler => sys::dxil_spv_resource_class_DXIL_SPV_RESOURCE_CLASS_SAMPLER,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MetaDescriptor {
    ResourceDescriptorHeapSize,

    RawDescriptorHeapView,

    DynamicViewInstancingOffsets,

    DynamicViewInstancingMask,
}

impl From<MetaDescriptor> for sys::dxil_spv_meta_descriptor {
    fn from(value: MetaDescriptor) -> Self {
        match value {
            MetaDescriptor::ResourceDescriptorHeapSize => {
                sys::dxil_spv_meta_descriptor_DXIL_SPV_META_DESCRIPTOR_RESOURCE_DESCRIPTOR_HEAP_SIZE
            }
            MetaDescriptor::RawDescriptorHeapView => {
                sys::dxil_spv_meta_descriptor_DXIL_SPV_META_DESCRIPTOR_RAW_DESCRIPTOR_HEAP_VIEW
            }
            MetaDescriptor::DynamicViewInstancingOffsets => {
                sys::dxil_spv_meta_descriptor_DXIL_SPV_META_DESCRIPTOR_DYNAMIC_VIEW_INSTANCING_OFFSETS
            }
            MetaDescriptor::DynamicViewInstancingMask => {
                sys::dxil_spv_meta_descriptor_DXIL_SPV_META_DESCRIPTOR_DYNAMIC_VIEW_INSTANCING_MASK
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MetaDescriptorKind {
    Invalid,

    PushConstant,

    PushBda,

    UboContainingConstant,

    UboContainingBda,

    ReadonlySsbo,
}

impl From<MetaDescriptorKind> for sys::dxil_spv_meta_descriptor_kind {
    fn from(value: MetaDescriptorKind) -> Self {
        match value {
            MetaDescriptorKind::Invalid => {
                sys::dxil_spv_meta_descriptor_kind_DXIL_SPV_META_DESCRIPTOR_KIND_INVALID
            }
            MetaDescriptorKind::PushConstant => {
                sys::dxil_spv_meta_descriptor_kind_DXIL_SPV_META_DESCRIPTOR_KIND_PUSH_CONSTANT
            }
            MetaDescriptorKind::PushBda => {
                sys::dxil_spv_meta_descriptor_kind_DXIL_SPV_META_DESCRIPTOR_KIND_PUSH_BDA
            }
            MetaDescriptorKind::UboContainingConstant => {
                sys::dxil_spv_meta_descriptor_kind_DXIL_SPV_META_DESCRIPTOR_KIND_UBO_CONTAINING_CONSTANT
            }
            MetaDescriptorKind::UboContainingBda => {
                sys::dxil_spv_meta_descriptor_kind_DXIL_SPV_META_DESCRIPTOR_KIND_UBO_CONTAINING_BDA
            }
            MetaDescriptorKind::ReadonlySsbo => {
                sys::dxil_spv_meta_descriptor_kind_DXIL_SPV_META_DESCRIPTOR_KIND_READONLY_SSBO
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RdatSubobjectKind {
    StateObjectConfig,

    GlobalRootSignature,

    LocalRootSignature,

    SubobjectToExportsAssociation,

    RaytracingShaderConfig,

    RaytracingPipelineConfig,

    HitGroup,

    RaytracingPipelineConfig1,

    Unknown,
}

impl From<sys::dxil_spv_rdat_subobject_kind> for RdatSubobjectKind {
    fn from(value: sys::dxil_spv_rdat_subobject_kind) -> Self {
        match value {
            sys::dxil_spv_rdat_subobject_kind_DXIL_SPV_RDAT_SUBOBJECT_KIND_STATE_OBJECT_CONFIG => {
                Self::StateObjectConfig
            }
            sys::dxil_spv_rdat_subobject_kind_DXIL_SPV_RDAT_SUBOBJECT_KIND_GLOBAL_ROOT_SIGNATURE => {
                Self::GlobalRootSignature
            }
            sys::dxil_spv_rdat_subobject_kind_DXIL_SPV_RDAT_SUBOBJECT_KIND_LOCAL_ROOT_SIGNATURE => {
                Self::LocalRootSignature
            }
            sys::dxil_spv_rdat_subobject_kind_DXIL_SPV_RDAT_SUBOBJECT_KIND_SUBOBJECT_TO_EXPORTS_ASSOCIATION => {
                Self::SubobjectToExportsAssociation
            }
            sys::dxil_spv_rdat_subobject_kind_DXIL_SPV_RDAT_SUBOBJECT_KIND_RAYTRACING_SHADER_CONFIG => {
                Self::RaytracingShaderConfig
            }
            sys::dxil_spv_rdat_subobject_kind_DXIL_SPV_RDAT_SUBOBJECT_KIND_RAYTRACING_PIPELINE_CONFIG => {
                Self::RaytracingPipelineConfig
            }
            sys::dxil_spv_rdat_subobject_kind_DXIL_SPV_RDAT_SUBOBJECT_KIND_HIT_GROUP => {
                Self::HitGroup
            }
            sys::dxil_spv_rdat_subobject_kind_DXIL_SPV_RDAT_SUBOBJECT_KIND_RAYTRACING_PIPELINE_CONFIG1 => {
                Self::RaytracingPipelineConfig1
            }
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RdatSubobject {
    pub kind: RdatSubobjectKind,

    pub name: String,

    pub hit_group_type: u32,

    pub exports: Vec<String>,

    pub payload: Vec<u8>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LogLevel {
    Debug,

    Warn,

    Error,
}

impl From<sys::dxil_spv_log_level> for LogLevel {
    fn from(value: sys::dxil_spv_log_level) -> Self {
        match value {
            sys::dxil_spv_log_level_DXIL_SPV_LOG_LEVEL_DEBUG => Self::Debug,
            sys::dxil_spv_log_level_DXIL_SPV_LOG_LEVEL_WARN => Self::Warn,
            sys::dxil_spv_log_level_DXIL_SPV_LOG_LEVEL_ERROR => Self::Error,
            _ => Self::Debug,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeInputData {
    pub node_id: String,

    pub payload_stride: u32,

    pub launch_type: u32,

    pub node_array_index: u32,

    pub dispatch_grid_offset: u32,

    pub dispatch_grid_type_bits: u32,

    pub dispatch_grid_components: u32,

    pub broadcast_grid: [u32; 3],

    pub thread_group_size_spec_id: [u32; 3],

    pub max_broadcast_grid_spec_id: [u32; 3],

    pub recursion_factor: u32,

    pub coalesce_factor: u32,

    pub node_share_input_id: String,

    pub node_share_input_array_index: u32,

    pub local_root_arguments_table_index: u32,

    pub is_indirect_bda_stride_program_entry_spec_id: u32,

    pub is_entry_point_spec_id: u32,

    pub dispatch_grid_is_upper_bound_spec_id: u32,

    pub is_static_broadcast_node_spec_id: u32,

    pub dispatch_grid_is_upper_bound: bool,

    pub node_track_rw_input_sharing: bool,

    pub is_program_entry: bool,
}

impl From<sys::dxil_spv_node_input_data> for NodeInputData {
    fn from(raw: sys::dxil_spv_node_input_data) -> Self {
        Self {
            node_id: if raw.node_id.is_null() {
                String::new()
            } else {
                unsafe { std::ffi::CStr::from_ptr(raw.node_id) }
                    .to_string_lossy()
                    .into_owned()
            },
            payload_stride: raw.payload_stride,
            launch_type: raw.launch_type as u32,
            node_array_index: raw.node_array_index,
            dispatch_grid_offset: raw.dispatch_grid_offset,
            dispatch_grid_type_bits: raw.dispatch_grid_type_bits,
            dispatch_grid_components: raw.dispatch_grid_components,
            broadcast_grid: raw.broadcast_grid,
            thread_group_size_spec_id: raw.thread_group_size_spec_id,
            max_broadcast_grid_spec_id: raw.max_broadcast_grid_spec_id,
            recursion_factor: raw.recursion_factor,
            coalesce_factor: raw.coalesce_factor,
            node_share_input_id: if raw.node_share_input_id.is_null() {
                String::new()
            } else {
                unsafe { std::ffi::CStr::from_ptr(raw.node_share_input_id) }
                    .to_string_lossy()
                    .into_owned()
            },
            node_share_input_array_index: raw.node_share_input_array_index,
            local_root_arguments_table_index: raw.local_root_arguments_table_index,
            is_indirect_bda_stride_program_entry_spec_id: raw
                .is_indirect_bda_stride_program_entry_spec_id,
            is_entry_point_spec_id: raw.is_entry_point_spec_id,
            dispatch_grid_is_upper_bound_spec_id: raw.dispatch_grid_is_upper_bound_spec_id,
            is_static_broadcast_node_spec_id: raw.is_static_broadcast_node_spec_id,
            dispatch_grid_is_upper_bound: raw.dispatch_grid_is_upper_bound != 0,
            node_track_rw_input_sharing: raw.node_track_rw_input_sharing != 0,
            is_program_entry: raw.is_program_entry != 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeOutputData {
    pub node_id: String,

    pub node_array_index: u32,

    pub node_array_size: u32,

    pub node_index_spec_constant_id: u32,

    pub max_records: u32,

    pub sparse_array: bool,
}

impl From<sys::dxil_spv_node_output_data> for NodeOutputData {
    fn from(raw: sys::dxil_spv_node_output_data) -> Self {
        Self {
            node_id: if raw.node_id.is_null() {
                String::new()
            } else {
                unsafe { std::ffi::CStr::from_ptr(raw.node_id) }
                    .to_string_lossy()
                    .into_owned()
            },
            node_array_index: raw.node_array_index,
            node_array_size: raw.node_array_size,
            node_index_spec_constant_id: raw.node_index_spec_constant_id,
            max_records: raw.max_records,
            sparse_array: raw.sparse_array != 0,
        }
    }
}
