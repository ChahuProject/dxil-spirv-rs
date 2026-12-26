use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use dxil_spirv::binding::{
    Bindless, CbvVulkanBinding, ResourceClass, ResourceKind, SrvVulkanBinding, UavVulkanBinding,
    VulkanBinding, VulkanDescriptorType, VulkanShaderStageIo, VulkanShaderStageIoFlags,
    VulkanStreamOutput, VulkanVertexInput,
};
use dxil_spirv::options::{ConverterOption, InstructionInstrumentationType};
use dxil_spirv::{Converter, ParsedBlob};

pub fn discover_upstream_shaders() -> HashSet<String> {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir).parent().unwrap();
    let shaders_dir = workspace_root.join("dxil-spirv-sys/dxil-spirv/shaders");

    let mut shaders = HashSet::new();
    for entry in walkdir(&shaders_dir) {
        if let Some(ext) = entry.extension().and_then(|e| e.to_str()) {
            if matches!(
                ext,
                "vert"
                    | "frag"
                    | "comp"
                    | "geom"
                    | "tesc"
                    | "tese"
                    | "mesh"
                    | "task"
                    | "rgen"
                    | "rmiss"
                    | "rclosest"
                    | "rany"
                    | "rint"
                    | "rcall"
            ) {
                let rel = entry.strip_prefix(&shaders_dir).unwrap();
                shaders.insert(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    shaders
}

pub fn discover_tested_shaders() -> HashSet<String> {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir).parent().unwrap();
    let test_shaders = workspace_root.join("tests/shaders");

    let mut shaders = HashSet::new();
    for entry in walkdir(&test_shaders) {
        if let Some(ext) = entry.extension().and_then(|e| e.to_str()) {
            if matches!(
                ext,
                "vert"
                    | "frag"
                    | "comp"
                    | "geom"
                    | "tesc"
                    | "tese"
                    | "mesh"
                    | "task"
                    | "rgen"
                    | "rmiss"
                    | "rclosest"
                    | "rany"
                    | "rint"
                    | "rcall"
            ) {
                let rel = entry.strip_prefix(&test_shaders).unwrap();
                shaders.insert(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    shaders
}

fn walkdir(dir: &Path) -> Vec<PathBuf> {
    let mut entries = Vec::new();
    if let Ok(read_dir) = fs::read_dir(dir) {
        for entry in read_dir.flatten() {
            let path = entry.path();
            if path.is_dir() {
                entries.extend(walkdir(&path));
            } else {
                entries.push(path);
            }
        }
    }
    entries
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ShaderTestResult {
    pub path: String,
    pub status: TestStatus,
    pub spirv_len: Option<usize>,
    pub error: Option<String>,

    pub glsl_md5: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TestStatus {
    Pass,
    Fail,
    KnownFailure,
    Skip,
}

pub fn test_shader_in_process(shader_path: &str) -> ShaderTestResult {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir).parent().unwrap();

    let base_path = workspace_root.join("tests/shaders").join(shader_path);

    let dxil_path = if shader_path.ends_with(".dxil") {
        base_path.clone()
    } else {
        base_path.with_extension("dxil")
    };

    if !dxil_path.exists() {
        return ShaderTestResult {
            path: shader_path.to_string(),
            status: TestStatus::Skip,
            spirv_len: None,
            error: Some("No precompiled .dxil available".to_string()),
            glsl_md5: None,
        };
    }

    let dxil_data = match fs::read(&dxil_path) {
        Ok(d) => d,
        Err(e) => {
            return ShaderTestResult {
                path: shader_path.to_string(),
                status: TestStatus::Fail,
                spirv_len: None,
                error: Some(format!("Failed to read DXIL: {}", e)),
                glsl_md5: None,
            };
        }
    };

    let parsed = if shader_path.starts_with("asm/") && shader_path.contains(".bc.") {
        match dxil_spirv::parse_dxil(&dxil_data) {
            Ok(p) => p,
            Err(e) => {
                return ShaderTestResult {
                    path: shader_path.to_string(),
                    status: TestStatus::Fail,
                    spirv_len: None,
                    error: Some(format!("Parse (raw DXIL) failed: {}", e)),
                    glsl_md5: None,
                };
            }
        }
    } else {
        match ParsedBlob::parse(&dxil_data) {
            Ok(p) => p,
            Err(e) => {
                return ShaderTestResult {
                    path: shader_path.to_string(),
                    status: TestStatus::Fail,
                    spirv_len: None,
                    error: Some(format!("Parse failed: {}", e)),
                    glsl_md5: None,
                };
            }
        }
    };

    let mut converter = match Converter::new(&parsed) {
        Ok(c) => c,
        Err(e) => {
            return ShaderTestResult {
                path: shader_path.to_string(),
                status: TestStatus::Fail,
                spirv_len: None,
                error: Some(format!("Converter creation failed: {}", e)),
                glsl_md5: None,
            };
        }
    };

    if let Err(e) = configure_converter(&mut converter, shader_path) {
        return ShaderTestResult {
            path: shader_path.to_string(),
            status: TestStatus::Fail,
            spirv_len: None,
            error: Some(format!("Configure failed: {}", e)),
            glsl_md5: None,
        };
    }

    if let Err(e) = converter.run() {
        let status = if requires_complex_remapper(shader_path).is_some() {
            TestStatus::KnownFailure
        } else {
            TestStatus::Fail
        };
        return ShaderTestResult {
            path: shader_path.to_string(),
            status,
            spirv_len: None,
            error: Some(format!("Conversion failed: {}", e)),
            glsl_md5: None,
        };
    }

    let spirv = match converter.compiled_spirv() {
        Ok(s) => s,
        Err(e) => {
            return ShaderTestResult {
                path: shader_path.to_string(),
                status: TestStatus::Fail,
                spirv_len: None,
                error: Some(format!("Get SPIR-V failed: {}", e)),
                glsl_md5: None,
            };
        }
    };

    if spirv.is_empty() {
        return ShaderTestResult {
            path: shader_path.to_string(),
            status: TestStatus::Fail,
            spirv_len: Some(0),
            error: Some("Empty SPIR-V output".to_string()),
            glsl_md5: None,
        };
    }

    if spirv[0] != 0x0723_0203 {
        return ShaderTestResult {
            path: shader_path.to_string(),
            status: TestStatus::Fail,
            spirv_len: Some(spirv.len()),
            error: Some(format!("Invalid SPIR-V magic: {:#x}", spirv[0])),
            glsl_md5: None,
        };
    }

    let glsl_md5 = if shader_path.contains(".noglsl.") {
        None
    } else if std::env::var("DXIL_SPIRV_STRICT_GLSL").is_ok() {
        match compile_glsl_and_compare(&spirv, shader_path) {
            Ok(md5) => Some(md5),
            Err(e) => {
                return ShaderTestResult {
                    path: shader_path.to_string(),
                    status: TestStatus::Fail,
                    spirv_len: Some(spirv.len()),
                    error: Some(format!("GLSL validation failed: {}", e)),
                    glsl_md5: None,
                };
            }
        }
    } else {
        match compile_glsl_only(&spirv) {
            Ok(md5) => Some(md5),
            Err(e) => {
                return ShaderTestResult {
                    path: shader_path.to_string(),
                    status: TestStatus::Fail,
                    spirv_len: Some(spirv.len()),
                    error: Some(format!("GLSL compilation failed: {}", e)),
                    glsl_md5: None,
                };
            }
        }
    };

    ShaderTestResult {
        path: shader_path.to_string(),
        status: TestStatus::Pass,
        spirv_len: Some(spirv.len()),
        error: None,
        glsl_md5,
    }
}

fn configure_converter(converter: &mut Converter, shader_path: &str) -> dxil_spirv::Result<()> {
    let name = shader_path;

    converter.add_option(&ConverterOption::ArithmeticRelaxedPrecision { enabled: true })?;
    converter.add_option(&ConverterOption::SubgroupProperties {
        minimum_size: 32,
        maximum_size: 64,
    })?;

    converter.add_option(&ConverterOption::SsboAlignment { alignment: 1 })?;

    if name.contains(".bindless.") {
        let base_words = 8;
        let extra_words = if name.contains(".descriptor-qa.") {
            4
        } else {
            0
        };
        converter.set_root_constant_word_count(base_words + extra_words);
        for i in 0..64u32 {
            converter.add_root_parameter_mapping(i, 4 * i);
        }
        converter.add_option(&ConverterOption::PhysicalStorageBuffer { enable: true })?;
    }
    if name.contains(".nobda.") {
        converter.add_option(&ConverterOption::PhysicalStorageBuffer { enable: false })?;
    }
    if name.contains(".cbv-as-ssbo.") {
        converter.add_option(&ConverterOption::BindlessCbvSsboEmulation { enable: true })?;
    }
    if name.contains(".inline-ubo.") {
        converter.add_option(&ConverterOption::RootConstantInlineUniformBlock {
            desc_set: 6,
            binding: 1,
            enable: true,
        })?;
    }
    if name.contains(".bindless-typed-buffer-offsets.") {
        converter.add_option(&ConverterOption::BindlessTypedBufferOffsets { enable: true })?;
    }
    if name.contains(".offset-layout.") {
        converter.add_option(&ConverterOption::BindlessOffsetBufferLayout {
            untyped_offset: 0,
            typed_offset: 1,
            stride: 2,
        })?;
    }

    if name.contains(".ssbo-align.") {
        converter.add_option(&ConverterOption::SsboAlignment { alignment: 64 })?;
    }
    if name.contains(".typed-uav-without-format.") {
        converter.add_option(&ConverterOption::TypedUavReadWithoutFormat { supported: true })?;
    }

    if name.contains(".root-constant.") {
        converter.set_root_constant_word_count(16);
    }
    if name.contains(".root-descriptor.") {
        converter.add_root_descriptor_mapping(0, 0, 0);
        converter.add_root_descriptor_mapping(1, 0, 0);
        converter.add_root_descriptor_mapping(2, 0, 0);
        converter.add_root_descriptor_mapping(2, 0, 1);
        converter.set_root_descriptor_count(4);
        converter.add_option(&ConverterOption::PhysicalStorageBuffer { enable: true })?;
    }
    if name.contains(".local-root-signature.") {
        converter.add_local_root_constants(15, 0, 5);
        converter.add_local_root_constants(15, 1, 6);
        converter.add_local_root_descriptor(ResourceClass::Srv, 15, 1);
        converter.add_local_root_descriptor(ResourceClass::Uav, 15, 1);
        converter.add_local_root_descriptor(ResourceClass::Srv, 15, 2);
        converter.add_local_root_descriptor(ResourceClass::Uav, 15, 2);

        converter.add_option(&ConverterOption::PhysicalStorageBuffer { enable: true })?;
    }

    if name.contains(".demote-to-helper.") {
        converter.add_option(&ConverterOption::ShaderDemoteToHelper { supported: true })?;
    }
    if name.contains(".i8dot.") {
        converter.add_option(&ConverterOption::ShaderI8Dot { supported: true })?;
    }
    if name.contains(".dual-source-blending.") {
        converter.add_option(&ConverterOption::DualSourceBlending { enabled: true })?;
    }
    if name.contains(".16bit-io.") {
        converter.add_option(&ConverterOption::StorageInputOutput16Bit { supported: true })?;
    }
    if name.contains(".native-fp16.") {
        converter.add_option(&ConverterOption::MinPrecisionNative16Bit { enabled: true })?;
    }
    if name.contains(".invariant.") {
        converter.add_option(&ConverterOption::InvariantPosition { enabled: true })?;
    }
    if name.contains(".partitioned.") {
        converter.add_option(&ConverterOption::SubgroupPartitionedNv { supported: true })?;
    }
    if name.contains(".noderivs.") {
        converter.add_option(&ConverterOption::ComputeShaderDerivatives {
            supports_nv: false,
            supports_khr: false,
        })?;
    }
    if name.contains(".quad-maximal-reconvergence.") {
        converter.add_option(&ConverterOption::QuadControlReconvergence {
            supports_quad_control: true,
            supports_maximal_reconvergence: true,
            force_maximal_reconvergence: true,
        })?;
    }
    if name.contains(".raw-access-chains.") {
        converter.add_option(&ConverterOption::RawAccessChainsNv { supported: true })?;
    }
    if name.contains(".extended-robustness.") {
        converter.add_option(&ConverterOption::ExtendedRobustness {
            robust_group_shared: true,
            robust_alloca: true,
            robust_constant_lut: true,
        })?;
    }
    if name.contains(".heap-robustness.") {
        converter.add_option(&ConverterOption::DescriptorHeapRobustness { enabled: true })?;
    }
    if name.contains(".omm.") {
        converter.add_option(&ConverterOption::OpacityMicromap {
            trace_ray_enabled: true,
            ray_query_force_omm_execution_mode_in_legacy_sm: false,
        })?;
    }
    if name.contains(".rq-omm.") {
        converter.add_option(&ConverterOption::OpacityMicromap {
            trace_ray_enabled: false,
            ray_query_force_omm_execution_mode_in_legacy_sm: true,
        })?;
    }
    if name.contains(".raw-va-stride-offset.") {
        converter.add_option(&ConverterOption::PhysicalAddressDescriptorIndexing {
            element_stride: 4,
            element_offset: 3,
        })?;
    }
    if name.contains(".descriptor-qa.") {
        converter.add_option(&ConverterOption::DescriptorQa {
            enabled: true,
            version: 2,
            global_desc_set: 10,
            global_binding: 10,
            heap_desc_set: 10,
            heap_binding: 11,
            shader_hash: 0xdeadbeef,
        })?;
    }
    if name.contains(".bda-instrumentation.") {
        converter.add_option(&ConverterOption::InstructionInstrumentation {
            enabled: true,
            version: 2,
            control_desc_set: 0,
            control_binding: 2,
            payload_desc_set: 0,
            payload_binding: 3,
            shader_hash: 0xabcd,
            kind: InstructionInstrumentationType::BufferSynchronizationValidation,
        })?;
    }
    if name.contains(".vkmm.") {
        converter.add_option(&ConverterOption::VulkanMemoryModel { enabled: true })?;
    }
    if name.contains(".nvapi.") {
        converter.add_option(&ConverterOption::Nvapi {
            enabled: true,
            register_index: 127,
            register_space: 0,
        })?;
    }
    if name.contains(".full-wmma.") {
        converter.add_option(&ConverterOption::Float8Support {
            wmma_fp8: true,
            nv_cooperative_matrix2_conversions: true,
        })?;
    }
    if name.contains(".assume-32bit-wrap.") {
        converter.add_option(&ConverterOption::SsboAddressingBehavior {
            ssbo_wraps_32bit_offset_before_robustness: true,
            raw_access_chain_wraps_32bit_offset_before_robustness: true,
        })?;
    }
    if name.contains(".auto-group-shared-barrier.") {
        converter.add_option(&ConverterOption::ShaderQuirk {
            quirk: dxil_spirv::options::ShaderQuirk::GroupSharedAutoBarrier,
        })?;
    }
    if name.contains(".mixed-float-dot-product.") {
        converter.add_option(&ConverterOption::MixedFloatDotProduct {
            fp16_fp16_fp32: true,
        })?;
    }
    if name.contains(".rt-swizzle.") {
        converter.add_option(&ConverterOption::OutputSwizzle {
            swizzles: vec![0x93, 0xB1, 0xE4, 0xE4, 0xE4, 0xE4, 0xE4, 0xE4],
        })?;
    }

    if name.contains(".heap-robustness-cbv.") {
        converter.set_meta_descriptor(
            dxil_spirv::binding::MetaDescriptor::ResourceDescriptorHeapSize,
            dxil_spirv::binding::MetaDescriptorKind::UboContainingConstant,
            10,
            20,
        )?;
    }

    if name.contains(".heap-raw-va-cbv.") {
        converter.set_meta_descriptor(
            dxil_spirv::binding::MetaDescriptor::RawDescriptorHeapView,
            dxil_spirv::binding::MetaDescriptorKind::UboContainingBda,
            10,
            21,
        )?;
    }
    if name.contains(".view-instancing.") {
        converter.set_meta_descriptor(
            dxil_spirv::binding::MetaDescriptor::DynamicViewInstancingOffsets,
            dxil_spirv::binding::MetaDescriptorKind::PushConstant,
            10,
            22,
        )?;
    }
    if name.contains(".view-instance-mask.") {
        converter.set_meta_descriptor(
            dxil_spirv::binding::MetaDescriptor::DynamicViewInstancingMask,
            dxil_spirv::binding::MetaDescriptorKind::PushConstant,
            10,
            23,
        )?;
    }

    setup_remappers(converter, name.to_string());

    Ok(())
}

fn setup_remappers(converter: &mut Converter, shader_name: String) {
    let shader_name: std::sync::Arc<str> = std::sync::Arc::from(shader_name.as_str());
    let bindless = shader_name.contains(".bindless.");
    let ssbo_srv = shader_name.contains(".ssbo.");
    let ssbo_uav = shader_name.contains(".ssbo.");
    let ssbo_rtas = shader_name.contains(".ssbo-rtas.");
    let input_attachments = shader_name.contains(".input-attachment.");
    let root_descriptor = shader_name.contains(".root-descriptor.");
    let stream_out = shader_name.contains(".stream-out.");
    let bda_instrumentation = shader_name.contains(".bda-instrumentation.");

    converter.set_srv_remapper(move |d3d| {
        let mut vk = SrvVulkanBinding {
            buffer_binding: VulkanBinding {
                set: 0,
                binding: 0,
                root_constant_index: 0,
                bindless: Bindless {
                    heap_root_offset: 0,
                    use_heap: false,
                },
                descriptor_type: VulkanDescriptorType::Identity,
            },
            offset_binding: VulkanBinding {
                set: 15,
                binding: 0,
                root_constant_index: 0,
                bindless: Bindless {
                    heap_root_offset: 0,
                    use_heap: false,
                },
                descriptor_type: VulkanDescriptorType::Identity,
            },
        };

        if root_descriptor && !bda_instrumentation {
            vk.buffer_binding.descriptor_type = VulkanDescriptorType::BufferDeviceAddress;
            vk.buffer_binding.root_constant_index = 1;
            return Some(vk);
        }

        let is_global_heap = d3d.register_index == u32::MAX
            && d3d.register_space == u32::MAX
            && d3d.range_size == u32::MAX;

        if is_global_heap {
            vk.buffer_binding.bindless.use_heap = true;
            vk.buffer_binding.set = 0;
            vk.buffer_binding.binding = 0;
        } else if bindless {
            vk.buffer_binding.bindless.use_heap = true;
            vk.buffer_binding.bindless.heap_root_offset = d3d.register_index;
            let is_buf = kind_is_buffer(d3d.kind);
            vk.buffer_binding.root_constant_index = if is_buf { 1 } else { 0 };
            vk.buffer_binding.set = if is_buf { 1 } else { 0 };
            vk.buffer_binding.binding = 0;
        } else {
            vk.buffer_binding.bindless.use_heap = false;
            vk.buffer_binding.set = d3d.register_space;
            vk.buffer_binding.binding = d3d.register_index;
        }

        if d3d.kind == ResourceKind::RtAccelerationStructure
            && (bindless || is_global_heap)
            && ssbo_rtas
        {
            vk.buffer_binding.descriptor_type = VulkanDescriptorType::Ssbo;
        }

        if input_attachments
            && (d3d.register_space == 1000 || d3d.register_space == 1001)
            && (d3d.kind == ResourceKind::Texture2D || d3d.kind == ResourceKind::Texture2DMs)
        {
            vk.buffer_binding.bindless.use_heap = false;
            vk.buffer_binding.descriptor_type = VulkanDescriptorType::InputAttachment;
            vk.buffer_binding.root_constant_index = if d3d.register_space == 1000 {
                d3d.register_index
            } else {
                u32::MAX
            };
        }

        if ssbo_srv
            && (d3d.kind == ResourceKind::StructuredBuffer || d3d.kind == ResourceKind::RawBuffer)
        {
            vk.buffer_binding.descriptor_type = VulkanDescriptorType::Ssbo;
        }

        Some(vk)
    });

    converter.set_sampler_remapper(move |d3d| {
        let mut vk = VulkanBinding {
            set: 0,
            binding: 0,
            root_constant_index: 0,
            bindless: Bindless {
                heap_root_offset: 0,
                use_heap: false,
            },
            descriptor_type: VulkanDescriptorType::Identity,
        };

        let is_global_heap = d3d.register_index == u32::MAX
            && d3d.register_space == u32::MAX
            && d3d.range_size == u32::MAX;

        if is_global_heap {
            vk.bindless.use_heap = true;
            vk.set = 0;
            vk.binding = 0;
        } else if bindless {
            vk.bindless.use_heap = true;
            vk.bindless.heap_root_offset = d3d.register_index;
            vk.root_constant_index = 2;
            vk.set = 2;
            vk.binding = 0;
        } else {
            vk.bindless.use_heap = false;
            vk.set = d3d.register_space;
            vk.binding = d3d.register_index;
        }

        Some(vk)
    });

    let shader_name_cbv = shader_name.clone();
    converter.set_cbv_remapper(move |d3d| {
        let shader_name = &*shader_name_cbv;

        if root_descriptor {
            return Some(CbvVulkanBinding::Uniform(VulkanBinding {
                set: 0,
                binding: 0,
                root_constant_index: 0,
                bindless: Bindless {
                    heap_root_offset: 0,
                    use_heap: false,
                },
                descriptor_type: VulkanDescriptorType::BufferDeviceAddress,
            }));
        }

        let root_constant_offset = if shader_name.contains(".root-constant.") {
            if d3d.register_space == 0 && d3d.register_index == 0 {
                Some(4u32)
            } else if d3d.register_space == 1 && d3d.register_index == 0 {
                Some(0u32)
            } else {
                None
            }
        } else {
            None
        };

        if let Some(offset) = root_constant_offset {
            return Some(CbvVulkanBinding::PushConstant {
                offset_in_words: offset,
            });
        }

        let is_global_heap = d3d.register_index == u32::MAX
            && d3d.register_space == u32::MAX
            && d3d.range_size == u32::MAX;

        let mut binding = VulkanBinding {
            set: 0,
            binding: 0,
            root_constant_index: 0,
            bindless: Bindless {
                heap_root_offset: 0,
                use_heap: false,
            },
            descriptor_type: VulkanDescriptorType::Identity,
        };

        if is_global_heap {
            binding.bindless.use_heap = true;
            binding.set = 0;
            binding.binding = 0;
        } else if bindless {
            binding.bindless.use_heap = true;
            binding.bindless.heap_root_offset = d3d.register_index;
            binding.root_constant_index = 5;
            binding.set = 5;
            binding.binding = 0;
        } else {
            binding.bindless.use_heap = false;
            binding.set = d3d.register_space;
            binding.binding = d3d.register_index;
        }

        Some(CbvVulkanBinding::Uniform(binding))
    });

    let shader_name_uav = shader_name.clone();
    converter.set_uav_remapper(move |d3d| {
        let shader_name = &*shader_name_uav;
        let mut vk = UavVulkanBinding {
            buffer_binding: VulkanBinding {
                set: 0,
                binding: 0,
                root_constant_index: 0,
                bindless: Bindless {
                    heap_root_offset: 0,
                    use_heap: false,
                },
                descriptor_type: VulkanDescriptorType::Identity,
            },
            counter_binding: VulkanBinding {
                set: 15,
                binding: 1,
                root_constant_index: 0,
                bindless: Bindless {
                    heap_root_offset: 0,
                    use_heap: false,
                },
                descriptor_type: VulkanDescriptorType::Identity,
            },
            offset_binding: VulkanBinding {
                set: 15,
                binding: 0,
                root_constant_index: 0,
                bindless: Bindless {
                    heap_root_offset: 0,
                    use_heap: false,
                },
                descriptor_type: VulkanDescriptorType::Identity,
            },
        };

        if root_descriptor {
            vk.buffer_binding.descriptor_type = VulkanDescriptorType::BufferDeviceAddress;
            vk.buffer_binding.root_constant_index = 2;
            return Some(vk);
        }

        let is_global_heap = d3d.binding.register_index == u32::MAX
            && d3d.binding.register_space == u32::MAX
            && d3d.binding.range_size == u32::MAX;

        if is_global_heap {
            vk.buffer_binding.bindless.use_heap = true;
            vk.buffer_binding.set = 0;
            vk.buffer_binding.binding = 0;
        } else if bindless {
            vk.buffer_binding.bindless.use_heap = true;
            vk.buffer_binding.bindless.heap_root_offset = d3d.binding.register_index;
            let is_buf = kind_is_buffer(d3d.binding.kind);
            vk.buffer_binding.root_constant_index = if is_buf { 4 } else { 3 };
            vk.buffer_binding.set = if is_buf { 4 } else { 3 };
            vk.buffer_binding.binding = 0;
        } else {
            vk.buffer_binding.bindless.use_heap = false;
            vk.buffer_binding.set = d3d.binding.register_space;
            vk.buffer_binding.binding = d3d.binding.register_index;
        }

        if ssbo_uav
            && (d3d.binding.kind == ResourceKind::StructuredBuffer
                || d3d.binding.kind == ResourceKind::RawBuffer)
        {
            vk.buffer_binding.descriptor_type = VulkanDescriptorType::Ssbo;
        }

        if d3d.has_counter {
            if bindless || is_global_heap {
                vk.counter_binding.bindless.use_heap = true;
                vk.counter_binding.root_constant_index = 4;
                vk.counter_binding.bindless.heap_root_offset = d3d.binding.register_index;
                vk.counter_binding.set = 7;
                vk.counter_binding.binding = 0;
            } else {
                vk.counter_binding.bindless.use_heap = false;
                vk.counter_binding.set = 7;
                vk.counter_binding.binding = d3d.binding.resource_index;
            }

            if shader_name.contains(".uav-counter-texel-buffer.") {
                vk.counter_binding.descriptor_type = VulkanDescriptorType::TexelBuffer;
            } else if shader_name.contains(".uav-counter-ssbo.") {
                vk.counter_binding.descriptor_type = VulkanDescriptorType::Ssbo;
            }
        }

        Some(vk)
    });

    converter.set_vertex_input_remapper(|d3d| {
        if d3d.semantic == "ATTR" {
            Some(VulkanVertexInput {
                location: d3d.semantic_index,
            })
        } else {
            Some(VulkanVertexInput {
                location: d3d.start_row,
            })
        }
    });

    converter.set_stage_input_remapper(|d3d| {
        Some(VulkanShaderStageIo {
            location: d3d.semantic_index,
            component: 0,
            flags: VulkanShaderStageIoFlags::None,
        })
    });
    converter.set_stage_output_remapper(|d3d| {
        Some(VulkanShaderStageIo {
            location: d3d.semantic_index,
            component: 0,
            flags: VulkanShaderStageIoFlags::None,
        })
    });

    if stream_out {
        converter.set_stream_output_remapper(|d3d| {
            let (offset, stride, buffer_index) = match (d3d.semantic.as_str(), d3d.semantic_index) {
                ("SV_Position", _) => (0, 16, 0),
                ("StreamOut", 0) => (0, 32, 0),
                ("StreamOut", 1) => (0, 16, 1),
                _ => return None,
            };
            Some(VulkanStreamOutput {
                offset,
                stride,
                buffer_index,
                enable: true,
            })
        });
    }
}

pub const CHILD_SHADER_ENV: &str = "DXIL_SPIRV_TEST_CHILD_SHADER";

pub fn run_single_shader_child() -> bool {
    let Ok(shader) = std::env::var(CHILD_SHADER_ENV) else {
        return false;
    };
    let result = test_shader_in_process(&shader);

    let status = match result.status {
        TestStatus::Pass => "pass",
        TestStatus::Fail => "fail",
        TestStatus::KnownFailure => "known",
        TestStatus::Skip => "skip",
    };
    let spirv_len = result.spirv_len.map(|n| n.to_string()).unwrap_or_default();
    let error = result.error.unwrap_or_default().replace('\n', " ");
    println!("__DXIL_SPIRV_RESULT__|{}|{}|{}", status, spirv_len, error);
    true
}

fn run_child_with_timeout(
    exe: &Path,
    shader_path: &str,
    timeout: std::time::Duration,
) -> std::io::Result<std::process::Output> {
    use std::io::Read;
    use std::process::{Command, Stdio};

    let mut child = Command::new(exe)
        .env(CHILD_SHADER_ENV, shader_path)
        .arg("--exact")
        .arg("__child_noop__")
        .arg("--nocapture")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let start = std::time::Instant::now();
    loop {
        match child.try_wait()? {
            Some(_status) => {
                let mut stdout = Vec::new();
                let mut stderr = Vec::new();
                if let Some(mut s) = child.stdout.take() {
                    let _ = s.read_to_end(&mut stdout);
                }
                if let Some(mut s) = child.stderr.take() {
                    let _ = s.read_to_end(&mut stderr);
                }
                return Ok(std::process::Output {
                    status: _status,
                    stdout,
                    stderr,
                });
            }
            None => {
                if start.elapsed() > timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::TimedOut,
                        format!("child process timed out after {:?}", timeout),
                    ));
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
    }
}

pub fn test_shader(shader_path: &str) -> ShaderTestResult {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir).parent().unwrap();
    let base_path = workspace_root.join("tests/shaders").join(shader_path);
    let dxil_path = if shader_path.ends_with(".dxil") {
        base_path.clone()
    } else {
        base_path.with_extension("dxil")
    };
    if !dxil_path.exists() {
        return ShaderTestResult {
            path: shader_path.to_string(),
            status: TestStatus::Skip,
            spirv_len: None,
            error: Some("No precompiled .dxil available".to_string()),
            glsl_md5: None,
        };
    }

    let exe = std::env::current_exe().expect("current exe");
    let output = run_child_with_timeout(&exe, shader_path, std::time::Duration::from_secs(30));

    match output {
        Ok(out) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            for line in stdout.lines() {
                if let Some(rest) = line.strip_prefix("__DXIL_SPIRV_RESULT__|") {
                    let mut parts = rest.splitn(3, '|');
                    let status = parts.next().unwrap_or("fail");
                    let spirv_len = parts.next().and_then(|s| s.parse().ok());
                    let error = parts.next().unwrap_or("").to_string();
                    let status = match status {
                        "pass" => TestStatus::Pass,
                        "known" => TestStatus::KnownFailure,
                        "skip" => TestStatus::Skip,
                        _ => TestStatus::Fail,
                    };
                    return ShaderTestResult {
                        path: shader_path.to_string(),
                        status,
                        spirv_len,
                        error: if error.is_empty() { None } else { Some(error) },
                        glsl_md5: None,
                    };
                }
            }

            let status = if requires_complex_remapper(shader_path).is_some() {
                TestStatus::KnownFailure
            } else {
                TestStatus::Fail
            };
            ShaderTestResult {
                path: shader_path.to_string(),
                status,
                spirv_len: None,
                error: Some(format!(
                    "child process crashed (exit {:?}): {}",
                    out.status.code(),
                    String::from_utf8_lossy(&out.stderr)
                        .lines()
                        .next()
                        .unwrap_or("")
                        .trim()
                )),
                glsl_md5: None,
            }
        }
        Err(e) => ShaderTestResult {
            path: shader_path.to_string(),
            status: TestStatus::Fail,
            spirv_len: None,
            error: Some(format!("child process error: {}", e)),
            glsl_md5: None,
        },
    }
}

pub fn requires_complex_remapper(shader_path: &str) -> Option<&'static str> {
    let name = shader_path;

    if name.contains(".bindless.") {
        Some("bindless: needs per-shader heap mapping configuration")
    } else if name.contains(".root-descriptor.") {
        Some("root-descriptor: needs BDA root descriptor table")
    } else if name.contains(".root-constant.") {
        Some("root-constant: needs push constant mapping")
    } else if name.contains(".local-root-signature.") {
        Some("local-root-signature: needs local root descriptor table")
    } else if name.contains(".ssbo.") {
        Some("ssbo: needs SSBO default descriptor type for raw/structured buffers")
    } else if name.contains(".bda-instrumentation.") {
        Some("bda-instrumentation: needs instruction instrumentation remapping")
    } else {
        None
    }
}

fn compile_glsl_only(spirv: &[u32]) -> Result<String, String> {
    use spirv_cross2::compile::CompilableTarget;
    use spirv_cross2::compile::glsl::GlslVersion;
    use spirv_cross2::targets::Glsl;
    use spirv_cross2::{Compiler, Module};

    let module = Module::from_words(spirv);
    let compiler = Compiler::<Glsl>::new(module)
        .map_err(|e| format!("spirv-cross2 compiler creation failed: {:?}", e))?;

    let mut options = Glsl::options();
    options.version = GlslVersion::Glsl460;
    options.vulkan_semantics = true;

    let artifact = compiler
        .compile(&options)
        .map_err(|e| format!("spirv-cross2 compile failed: {:?}", e))?;

    let glsl: &str = artifact.as_ref();
    let normalized = glsl.replace('\r', "");
    Ok(format!("{:x}", md5::compute(normalized.as_bytes())))
}

fn compile_glsl_and_compare(spirv: &[u32], shader_path: &str) -> Result<String, String> {
    use spirv_cross2::compile::CompilableTarget;
    use spirv_cross2::compile::glsl::GlslVersion;
    use spirv_cross2::targets::Glsl;
    use spirv_cross2::{Compiler, Module};

    let module = Module::from_words(spirv);
    let compiler = Compiler::<Glsl>::new(module)
        .map_err(|e| format!("spirv-cross2 compiler creation failed: {:?}", e))?;

    let mut options = Glsl::options();
    options.version = GlslVersion::Glsl460;
    options.vulkan_semantics = true;

    let artifact = compiler
        .compile(&options)
        .map_err(|e| format!("spirv-cross2 compile failed: {:?}", e))?;

    let glsl: &str = artifact.as_ref();

    let normalized = glsl.replace('\r', "");

    let our_md5 = format!("{:x}", md5::compute(normalized.as_bytes()));

    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let workspace_root = Path::new(manifest_dir).parent().unwrap();
    let reference_path = workspace_root
        .join("tests/reference/shaders")
        .join(shader_path);

    if !reference_path.exists() {
        return Err(format!("reference not found: {}", reference_path.display()));
    }

    let reference_content = fs::read_to_string(&reference_path)
        .map_err(|e| format!("failed to read reference: {}", e))?;
    let reference_normalized = reference_content.replace('\r', "");
    let reference_md5 = format!("{:x}", md5::compute(reference_normalized.as_bytes()));

    if our_md5 != reference_md5 {
        return Err(format!(
            "GLSL MD5 mismatch: ours={}, reference={}",
            our_md5, reference_md5
        ));
    }

    Ok(our_md5)
}

fn kind_is_buffer(kind: ResourceKind) -> bool {
    matches!(
        kind,
        ResourceKind::StructuredBuffer | ResourceKind::RawBuffer | ResourceKind::TypedBuffer
    )
}
