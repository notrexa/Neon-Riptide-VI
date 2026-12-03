//! Interposes `XboxBvhBuilder.dll` when `VICTORY_BVH_STUB=1` is set (off by default).
//!
//! When the ray-tracing structure builder's GPU shaders are off, the dispatches
//! recorded by `XboxBvhBuilder.dll` are dropped on the host GPU anyway (up to
//! 4,400+ dispatches/frame in dense scenes), while the library still allocates
//! upload buffers and descriptors on the CPU. With `VICTORY_BVH_STUB=1`, those
//! build, copy, rehydrate, and validation calls return immediately without
//! recording wasted CPU work or upload allocations.
//!
//! Adapted from upstream `foxhound` v0.8.3.5 (PR #418, GPL-3.0-or-later).

use std::ffi::c_void;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use victory_loader::{ImportResolver, Provenance, Resolution};
use victory_pe::ImportSymbol;

/// The library's file name.
pub const BUILDER_DLL: &str = "XboxBvhBuilder.dll";

/// Whether `XboxBvhBuilder.dll` builds, copies, rehydrations, and validations
/// are skipped (`VICTORY_BVH_STUB=0` disables; on by default when
/// `VICTORY_BVH_BUILDER=1` is not set).
pub fn stub() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let asked = std::env::var_os("VICTORY_BVH_STUB").is_none_or(|v| v != "0");
        let builder = std::env::var_os("VICTORY_BVH_BUILDER").is_some_and(|v| v == "1");
        let on = asked && !builder;
        if on {
            println!("bvh            XboxBvhBuilder.dll stubbed (VICTORY_BVH_STUB=1)");
        }
        on
    })
}

const STUBBED: [(&str, Stub); 8] = [
    (
        "?BuildRaytracingAccelerationStructure@XboxBvhBuilder@@QEAAXPEAUID3D12GraphicsCommandList4@@PEBUD3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC@@IPEBUD3D12_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO_DESC@@@Z",
        Stub::Build,
    ),
    (
        "?BuildRaytracingAccelerationStructureBatched2X@XboxBvhBuilder@@QEAAXPEAUID3D12GraphicsCommandList6@@IPEBUD3D12XBOX_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_BATCHED_DESC2@@@Z",
        Stub::Batched,
    ),
    (
        "?CopyRaytracingAccelerationStructure@XboxBvhBuilder@@QEAAXPEAUID3D12GraphicsCommandList4@@_K1W4D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE@@@Z",
        Stub::Copy,
    ),
    (
        "?RehydrateRaytracingAccelerationStructureBatched2X@XboxBvhBuilder@@QEAAJPEAUID3D12GraphicsCommandList8@@IPEBUD3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC@@PEB_K@Z",
        Stub::Rehydrate,
    ),
    (
        "?RehydrateRaytracingAccelerationStructureBatchedX@XboxBvhBuilder@@QEAAJPEAUID3D12GraphicsCommandList8@@IPEBUD3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC@@@Z",
        Stub::Rehydrate,
    ),
    (
        "?RehydrateRaytracingAccelerationStructureX@XboxBvhBuilder@@QEAAJPEAUID3D12Device11@@PEBUD3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC@@@Z",
        Stub::Rehydrate,
    ),
    (
        "?CpuValidateResultX@XboxBvhBuilder@@QEAAXPEAUID3D12GraphicsCommandList4@@PEBUD3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC@@@Z",
        Stub::Nothing,
    ),
    (
        "?ValidateRehydrateAccelerationStructureBuildDesc@XboxBvhBuilder@@QEAAJPEBUD3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_DESC@@@Z",
        Stub::Valid,
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stub {
    Build,
    Batched,
    Copy,
    Rehydrate,
    Nothing,
    Valid,
}

static SKIPPED: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

fn stub_for(name: &str) -> Option<usize> {
    let (_, kind) = STUBBED.iter().find(|(n, _)| *n == name)?;
    let ours = match kind {
        Stub::Build => stub_build as *const () as usize,
        Stub::Batched => stub_batched as *const () as usize,
        Stub::Copy => stub_copy as *const () as usize,
        Stub::Rehydrate => stub_rehydrate as *const () as usize,
        Stub::Nothing => stub_nothing as *const () as usize,
        Stub::Valid => stub_valid as *const () as usize,
    };
    tracing::info!(
        name,
        "acceleration-structure builder: skipped (VICTORY_BVH_STUB=1; its structures are not used)"
    );
    Some(ours)
}

fn skip(kind: usize) -> Option<u64> {
    let n = SKIPPED[kind].fetch_add(1, Relaxed) + 1;
    (n == 1 || n.is_multiple_of(65536)).then_some(n)
}

extern "system" fn stub_build(
    _this: *mut c_void,
    _list: *mut c_void,
    _desc: *const c_void,
    posts: u32,
    _post: *const c_void,
) {
    static ASKED: std::sync::Once = std::sync::Once::new();
    if posts > 0 {
        ASKED.call_once(|| {
            tracing::warn!(
                posts,
                "acceleration-structure builder: skipped build asked for post-build info (VICTORY_BVH_STUB)"
            );
        });
    }
    if let Some(n) = skip(0) {
        tracing::info!(n, "acceleration-structure builder: builds skipped (VICTORY_BVH_STUB)");
    }
}

extern "system" fn stub_batched(
    _this: *mut c_void,
    _list: *mut c_void,
    _count: u32,
    _descs: *const c_void,
) {
    if let Some(n) = skip(0) {
        tracing::info!(n, "acceleration-structure builder: builds skipped (VICTORY_BVH_STUB)");
    }
}

extern "system" fn stub_copy(
    _this: *mut c_void,
    _list: *mut c_void,
    _dest: u64,
    _source: u64,
    _mode: u32,
) {
    if let Some(n) = skip(1) {
        tracing::info!(n, "acceleration-structure builder: copies skipped (VICTORY_BVH_STUB)");
    }
}

extern "system" fn stub_rehydrate(
    _this: *mut c_void,
    _a: *mut c_void,
    _b: u64,
    _c: *const c_void,
    _d: *const c_void,
) -> i32 {
    if let Some(n) = skip(2) {
        tracing::info!(n, "acceleration-structure builder: rehydrations skipped (VICTORY_BVH_STUB)");
    }
    0
}

extern "system" fn stub_nothing(_this: *mut c_void, _list: *mut c_void, _desc: *const c_void) {
    if let Some(n) = skip(3) {
        tracing::info!(n, "acceleration-structure builder: validations skipped (VICTORY_BVH_STUB)");
    }
}

extern "system" fn stub_valid(_this: *mut c_void, _desc: *const c_void) -> i32 {
    if let Some(n) = skip(3) {
        tracing::info!(n, "acceleration-structure builder: validations skipped (VICTORY_BVH_STUB)");
    }
    0
}

/// Binds `XboxBvhBuilder.dll` imports to no-op stubs when `VICTORY_BVH_STUB=1`.
pub struct Interpose<'a> {
    pub inner: &'a dyn ImportResolver,
}

impl ImportResolver for Interpose<'_> {
    fn resolve(&self, dll: &str, symbol: &ImportSymbol) -> Resolution {
        let found = self.inner.resolve(dll, symbol);
        if !dll.eq_ignore_ascii_case(BUILDER_DLL) || !stub() {
            return found;
        }
        if let (Resolution::Found { .. }, ImportSymbol::Name { name, .. }) = (&found, symbol)
            && let Some(ours) = stub_for(name)
        {
            return Resolution::Found {
                address: ours,
                provenance: Provenance::Hle,
            };
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stub_table_resolves_build_and_leaves_prebuild_alone() {
        assert!(stub_for(STUBBED[0].0).is_some());
        assert!(stub_for(STUBBED[1].0).is_some());
        assert!(stub_for(STUBBED[7].0).is_some());
        assert!(
            stub_for("?GetRaytracingAccelerationStructurePrebuildInfo@XboxBvhBuilder@@QEAAXPEBUD3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS@@PEBUD3D12XBOX_XDXR_STREAM_DESC@@PEAUD3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO@@@Z")
                .is_none()
        );
    }
}
