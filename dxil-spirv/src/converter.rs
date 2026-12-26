use crate::error::{Error, Result, check};
use crate::options::ConverterOption;
use crate::parsed_blob::ParsedBlob;
use crate::remapper::{
    CbvRemapper, RemapperHolder, SamplerRemapper, SrvRemapper, StageInputRemapper,
    StageOutputRemapper, StreamOutputRemapper, UavRemapper, VertexInputRemapper,
};
use dxil_spirv_sys as sys;
use std::ffi::{CStr, CString};

pub struct Converter {
    handle: sys::dxil_spv_converter,

    _remappers: Option<Box<RemapperHolder>>,
}

impl std::fmt::Debug for Converter {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Converter")
            .field("handle", &self.handle)
            .finish()
    }
}

impl Converter {
    pub fn new(blob: &ParsedBlob) -> Result<Self> {
        let mut handle: sys::dxil_spv_converter = std::ptr::null_mut();
        let result = unsafe { sys::dxil_spv_create_converter(blob.handle, &mut handle) };
        check(result)?;
        if handle.is_null() {
            return Err(Error::NoOutput);
        }
        Ok(Self {
            handle,
            _remappers: None,
        })
    }

    pub fn new_with_reflection(blob: &ParsedBlob, reflection: &ParsedBlob) -> Result<Self> {
        let mut handle: sys::dxil_spv_converter = std::ptr::null_mut();
        let result = unsafe {
            sys::dxil_spv_create_converter_with_reflection(
                blob.handle,
                reflection.handle,
                &mut handle,
            )
        };
        check(result)?;
        if handle.is_null() {
            return Err(Error::NoOutput);
        }
        Ok(Self {
            handle,
            _remappers: None,
        })
    }

    pub fn run(&self) -> Result<()> {
        let result = unsafe { sys::dxil_spv_converter_run(self.handle) };
        check(result)
    }

    pub fn compiled_spirv(&self) -> Result<Vec<u32>> {
        let mut compiled = sys::dxil_spv_compiled_spirv {
            data: std::ptr::null(),
            size: 0,
        };
        let result =
            unsafe { sys::dxil_spv_converter_get_compiled_spirv(self.handle, &mut compiled) };
        check(result)?;
        if compiled.data.is_null() || compiled.size == 0 {
            return Err(Error::NoOutput);
        }
        let words =
            unsafe { std::slice::from_raw_parts(compiled.data.cast::<u32>(), compiled.size / 4) };
        Ok(words.to_vec())
    }

    pub fn set_entry_point(&mut self, entry_point: &str) -> Result<()> {
        let c_entry = CString::new(entry_point).map_err(|_| Error::InvalidString)?;
        unsafe { sys::dxil_spv_converter_set_entry_point(self.handle, c_entry.as_ptr()) };
        Ok(())
    }

    pub fn compiled_entry_point(&self) -> Result<Option<String>> {
        let mut ptr: *const std::os::raw::c_char = std::ptr::null();
        let result =
            unsafe { sys::dxil_spv_converter_get_compiled_entry_point(self.handle, &mut ptr) };
        check(result)?;
        if ptr.is_null() {
            return Ok(None);
        }
        let s = unsafe { CStr::from_ptr(ptr) }
            .to_string_lossy()
            .into_owned();
        Ok(Some(s))
    }

    pub fn add_option(&mut self, option: &ConverterOption) -> Result<()> {
        if !option.is_supported() {
            return Err(Error::UnsupportedFeature(option.kind() as u32));
        }
        let (_base, data) = option.to_raw();
        let base = data.as_base();
        let result = unsafe { sys::dxil_spv_converter_add_option(self.handle, base) };
        check(result)
    }

    pub fn uses_subgroup_size(&self) -> bool {
        unsafe { sys::dxil_spv_converter_uses_subgroup_size(self.handle) == 1 }
    }

    pub fn compute_workgroup_dimensions(&self) -> Result<(u32, u32, u32)> {
        let (mut x, mut y, mut z) = (0u32, 0u32, 0u32);
        let result = unsafe {
            sys::dxil_spv_converter_get_compute_workgroup_dimensions(
                self.handle,
                &mut x,
                &mut y,
                &mut z,
            )
        };
        check(result)?;
        Ok((x, y, z))
    }

    pub fn compute_required_wave_size(&self) -> Result<Option<u32>> {
        let mut size = 0u32;
        let result = unsafe {
            sys::dxil_spv_converter_get_compute_required_wave_size(self.handle, &mut size)
        };
        check(result)?;
        Ok(if size == 0 { None } else { Some(size) })
    }

    pub fn compute_wave_size_range(&self) -> Result<(u32, u32, u32)> {
        let (mut min, mut max, mut preferred) = (0u32, 0u32, 0u32);
        let result = unsafe {
            sys::dxil_spv_converter_get_compute_wave_size_range(
                self.handle,
                &mut min,
                &mut max,
                &mut preferred,
            )
        };
        check(result)?;
        Ok((min, max, preferred))
    }

    pub fn compute_heuristic_min_wave_size(&self) -> Result<u32> {
        let mut size = 0u32;
        let result = unsafe {
            sys::dxil_spv_converter_get_compute_heuristic_min_wave_size(self.handle, &mut size)
        };
        check(result)?;
        Ok(size)
    }

    pub fn compute_heuristic_max_wave_size(&self) -> Result<u32> {
        let mut size = 0u32;
        let result = unsafe {
            sys::dxil_spv_converter_get_compute_heuristic_max_wave_size(self.handle, &mut size)
        };
        check(result)?;
        Ok(size)
    }

    pub fn patch_vertex_count(&self) -> Result<u32> {
        let mut count = 0u32;
        let result =
            unsafe { sys::dxil_spv_converter_get_patch_vertex_count(self.handle, &mut count) };
        check(result)?;
        Ok(count)
    }

    pub fn patch_location_offset(&self) -> Result<u32> {
        let mut offset = 0u32;
        let result =
            unsafe { sys::dxil_spv_converter_get_patch_location_offset(self.handle, &mut offset) };
        check(result)?;
        Ok(offset)
    }

    pub fn set_patch_location_offset(&mut self, offset: u32) {
        unsafe { sys::dxil_spv_converter_set_patch_location_offset(self.handle, offset) };
    }

    pub fn uses_shader_feature(&self, feature: ShaderFeature) -> bool {
        unsafe { sys::dxil_spv_converter_uses_shader_feature(self.handle, feature.into()) == 1 }
    }

    pub fn analysis_warnings(&self) -> Option<String> {
        let ptr = unsafe { sys::dxil_spv_converter_get_analysis_warnings(self.handle) };
        if ptr.is_null() {
            return None;
        }
        Some(
            unsafe { CStr::from_ptr(ptr) }
                .to_string_lossy()
                .into_owned(),
        )
    }

    pub fn set_srv_remapper<F>(&mut self, callback: F)
    where
        F: FnMut(&crate::binding::D3dBinding) -> Option<crate::binding::SrvVulkanBinding>
            + Send
            + 'static,
    {
        let boxed = Box::new(callback);
        let (remapper, cb, userdata) = SrvRemapper::register(boxed);
        let holder = self
            ._remappers
            .get_or_insert_with(|| Box::new(RemapperHolder::default()));
        holder.srv = Some(remapper);
        unsafe { sys::dxil_spv_converter_set_srv_remapper(self.handle, cb, userdata) };
    }

    pub fn set_uav_remapper<F>(&mut self, callback: F)
    where
        F: FnMut(&crate::binding::UavD3dBinding) -> Option<crate::binding::UavVulkanBinding>
            + Send
            + 'static,
    {
        let boxed = Box::new(callback);
        let (remapper, cb, userdata) = UavRemapper::register(boxed);
        let holder = self
            ._remappers
            .get_or_insert_with(|| Box::new(RemapperHolder::default()));
        holder.uav = Some(remapper);
        unsafe { sys::dxil_spv_converter_set_uav_remapper(self.handle, cb, userdata) };
    }

    pub fn set_cbv_remapper<F>(&mut self, callback: F)
    where
        F: FnMut(&crate::binding::D3dBinding) -> Option<crate::binding::CbvVulkanBinding>
            + Send
            + 'static,
    {
        let boxed = Box::new(callback);
        let (remapper, cb, userdata) = CbvRemapper::register(boxed);
        let holder = self
            ._remappers
            .get_or_insert_with(|| Box::new(RemapperHolder::default()));
        holder.cbv = Some(remapper);
        unsafe { sys::dxil_spv_converter_set_cbv_remapper(self.handle, cb, userdata) };
    }

    pub fn set_sampler_remapper<F>(&mut self, callback: F)
    where
        F: FnMut(&crate::binding::D3dBinding) -> Option<crate::binding::VulkanBinding>
            + Send
            + 'static,
    {
        let boxed = Box::new(callback);
        let (remapper, cb, userdata) = SamplerRemapper::register(boxed);
        let holder = self
            ._remappers
            .get_or_insert_with(|| Box::new(RemapperHolder::default()));
        holder.sampler = Some(remapper);
        unsafe { sys::dxil_spv_converter_set_sampler_remapper(self.handle, cb, userdata) };
    }

    pub fn set_vertex_input_remapper<F>(&mut self, callback: F)
    where
        F: FnMut(&crate::binding::D3dVertexInput) -> Option<crate::binding::VulkanVertexInput>
            + Send
            + 'static,
    {
        let boxed = Box::new(callback);
        let (remapper, cb, userdata) = VertexInputRemapper::register(boxed);
        let holder = self
            ._remappers
            .get_or_insert_with(|| Box::new(RemapperHolder::default()));
        holder.vertex_input = Some(remapper);
        unsafe { sys::dxil_spv_converter_set_vertex_input_remapper(self.handle, cb, userdata) };
    }

    pub fn set_stage_input_remapper<F>(&mut self, callback: F)
    where
        F: FnMut(&crate::binding::D3dShaderStageIo) -> Option<crate::binding::VulkanShaderStageIo>
            + Send
            + 'static,
    {
        let boxed = Box::new(callback);
        let (remapper, cb, userdata) = StageInputRemapper::register(boxed);
        let holder = self
            ._remappers
            .get_or_insert_with(|| Box::new(RemapperHolder::default()));
        holder.stage_input = Some(remapper);
        unsafe { sys::dxil_spv_converter_set_stage_input_remapper(self.handle, cb, userdata) };
    }

    pub fn set_stage_output_remapper<F>(&mut self, callback: F)
    where
        F: FnMut(&crate::binding::D3dShaderStageIo) -> Option<crate::binding::VulkanShaderStageIo>
            + Send
            + 'static,
    {
        let boxed = Box::new(callback);
        let (remapper, cb, userdata) = StageOutputRemapper::register(boxed);
        let holder = self
            ._remappers
            .get_or_insert_with(|| Box::new(RemapperHolder::default()));
        holder.stage_output = Some(remapper);
        unsafe { sys::dxil_spv_converter_set_stage_output_remapper(self.handle, cb, userdata) };
    }

    pub fn set_stream_output_remapper<F>(&mut self, callback: F)
    where
        F: FnMut(&crate::binding::D3dStreamOutput) -> Option<crate::binding::VulkanStreamOutput>
            + Send
            + 'static,
    {
        let boxed = Box::new(callback);
        let (remapper, cb, userdata) = StreamOutputRemapper::register(boxed);
        let holder = self
            ._remappers
            .get_or_insert_with(|| Box::new(RemapperHolder::default()));
        holder.stream_output = Some(remapper);
        unsafe { sys::dxil_spv_converter_set_stream_output_remapper(self.handle, cb, userdata) };
    }

    pub fn set_root_constant_word_count(&mut self, count: u32) {
        unsafe { sys::dxil_spv_converter_set_root_constant_word_count(self.handle, count) };
    }

    pub fn set_root_descriptor_count(&mut self, count: u32) {
        unsafe { sys::dxil_spv_converter_set_root_descriptor_count(self.handle, count) };
    }

    pub fn add_local_root_constants(
        &mut self,
        register_space: u32,
        register_index: u32,
        num_words: u32,
    ) {
        unsafe {
            sys::dxil_spv_converter_add_local_root_constants(
                self.handle,
                register_space,
                register_index,
                num_words,
            )
        };
    }

    pub fn add_local_root_descriptor(
        &mut self,
        resource_class: crate::binding::ResourceClass,
        register_space: u32,
        register_index: u32,
    ) {
        unsafe {
            sys::dxil_spv_converter_add_local_root_descriptor(
                self.handle,
                resource_class.into(),
                register_space,
                register_index,
            )
        };
    }

    pub fn add_local_root_descriptor_table(
        &mut self,
        resource_class: crate::binding::ResourceClass,
        register_space: u32,
        register_index: u32,
        num_descriptors_in_range: u32,
        offset_in_heap: u32,
    ) {
        unsafe {
            sys::dxil_spv_converter_add_local_root_descriptor_table(
                self.handle,
                resource_class.into(),
                register_space,
                register_index,
                num_descriptors_in_range,
                offset_in_heap,
            )
        };
    }

    pub fn begin_local_root_descriptor_table(&mut self) -> Result<()> {
        let result =
            unsafe { sys::dxil_spv_converter_begin_local_root_descriptor_table(self.handle) };
        check(result)
    }

    pub fn end_local_root_descriptor_table(&mut self) -> Result<()> {
        let result =
            unsafe { sys::dxil_spv_converter_end_local_root_descriptor_table(self.handle) };
        check(result)
    }

    pub fn add_root_parameter_mapping(&mut self, root_parameter_index: u32, offset: u32) {
        unsafe {
            sys::dxil_spv_converter_add_root_parameter_mapping(
                self.handle,
                root_parameter_index,
                offset,
            )
        };
    }

    pub fn add_root_descriptor_mapping(
        &mut self,
        root_parameter_index: u32,
        desc_set: u32,
        binding: u32,
    ) {
        unsafe {
            sys::dxil_spv_converter_add_root_descriptor_mapping(
                self.handle,
                root_parameter_index,
                desc_set,
                binding,
            )
        };
    }

    pub fn add_non_semantic_debug_info(&mut self, tag: &str, data: &[u8]) -> Result<()> {
        let c_tag = CString::new(tag).map_err(|_| Error::InvalidString)?;
        unsafe {
            sys::dxil_spv_converter_add_non_semantic_debug_info(
                self.handle,
                c_tag.as_ptr(),
                data.as_ptr().cast(),
                data.len(),
            )
        };
        Ok(())
    }

    pub fn set_meta_descriptor(
        &mut self,
        meta: crate::binding::MetaDescriptor,
        kind: crate::binding::MetaDescriptorKind,
        desc_set: u32,
        binding_or_push_index: u32,
    ) -> Result<()> {
        let result = unsafe {
            sys::dxil_spv_converter_set_meta_descriptor(
                self.handle,
                meta.into(),
                kind.into(),
                desc_set,
                binding_or_push_index,
            )
        };
        check(result)
    }

    pub fn is_multiview_compatible(&self) -> Result<bool> {
        let mut result = 0u8;
        let res =
            unsafe { sys::dxil_spv_converter_is_multiview_compatible(self.handle, &mut result) };
        check(res)?;
        Ok(result != 0)
    }
}

impl Drop for Converter {
    fn drop(&mut self) {
        drop(self._remappers.take());
        if !self.handle.is_null() {
            unsafe { sys::dxil_spv_converter_free(self.handle) };
        }
    }
}

unsafe impl Send for Converter {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShaderFeature {
    Native16BitOperations,
}

impl From<ShaderFeature> for sys::dxil_spv_shader_feature {
    fn from(value: ShaderFeature) -> Self {
        match value {
            ShaderFeature::Native16BitOperations => {
                sys::dxil_spv_shader_feature_DXIL_SPV_SHADER_FEATURE_NATIVE_16BIT_OPERATIONS
            }
        }
    }
}
