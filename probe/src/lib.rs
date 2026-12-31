use serde_json::{Value, json};
use std::ffi::{CStr, c_char, c_int, c_uint, c_void};

#[cfg(not(target_arch = "aarch64"))]
const CUDA_VERSION: &str = include_str!("../cuda-version");
#[cfg(not(target_arch = "aarch64"))]
const CUDA_TARGETS: &str = include_str!("../cuda-targets");
#[cfg(target_arch = "aarch64")]
const CUDA_VERSION: &str = include_str!("../cuda-version-arm64");
#[cfg(target_arch = "aarch64")]
const CUDA_TARGETS: &str = include_str!("../cuda-targets-arm64");
const CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MAJOR: c_int = 75;
const CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MINOR: c_int = 76;
#[cfg(any(target_os = "linux", windows))]
const ROCM_TARGETS: &str = include_str!("../rocm-targets");
#[cfg(windows)]
const HIP_PROPERTIES_GCN_ARCH_NAME: usize = 1160;
const VK_API_1_2: u32 = (1 << 22) | (2 << 12);
const VK_DEVICE_TYPE_INTEGRATED_GPU: u32 = 1;
const VK_DEVICE_TYPE_DISCRETE_GPU: u32 = 2;
const VK_DEVICE_TYPE_CPU: u32 = 4;
const VK_MEMORY_HEAP_DEVICE_LOCAL_BIT: u32 = 1;
const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2: u32 = 1000059001;
const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES: u32 = 1000071004;
const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRIVER_PROPERTIES: u32 = 1000196000;
const VK_DRIVER_ID_AMD_PROPRIETARY: u32 = 1;
const VK_DRIVER_ID_AMD_OPEN_SOURCE: u32 = 2;
const VK_DRIVER_ID_MESA_RADV: u32 = 3;
const VK_DRIVER_ID_NVIDIA_PROPRIETARY: u32 = 4;
const VK_DRIVER_ID_INTEL_PROPRIETARY_WINDOWS: u32 = 5;
const VK_DRIVER_ID_INTEL_OPEN_SOURCE_MESA: u32 = 6;
const VK_DRIVER_ID_QUALCOMM_PROPRIETARY: u32 = 8;
const VK_DRIVER_ID_MOLTENVK: u32 = 14;
const VK_DRIVER_ID_MESA_TURNIP: u32 = 18;
const VK_DRIVER_ID_MESA_DOZEN: u32 = 23;
const VK_DRIVER_ID_MESA_NVK: u32 = 24;
const VK_VENDOR_ID_AMD: u32 = 0x1002;
const VK_VENDOR_ID_INTEL: u32 = 0x8086;
const VK_VENDOR_ID_NVIDIA: u32 = 0x10de;
const VK_VENDOR_ID_QUALCOMM: u32 = 0x5143;
const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES: u32 = 49;
const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2: u32 = 1000059000;

pub fn devices() -> Value {
    let mut devices = Vec::new();
    for (index, name, memory) in cuda() {
        devices
            .push(json!({"backend": "cuda", "index": index, "name": name, "memoryTotal": memory}));
    }
    for (index, name, memory) in rocm() {
        devices
            .push(json!({"backend": "rocm", "index": index, "name": name, "memoryTotal": memory}));
    }
    if let Some((name, memory)) = metal() {
        devices.push(json!({"backend": "metal", "index": 0, "name": name, "memoryTotal": memory}));
    }
    for (index, name, memory) in vulkan() {
        devices.push(
            json!({"backend": "vulkan", "index": index, "name": name, "memoryTotal": memory}),
        );
    }
    let (name, memory) = cpu();
    devices.push(json!({"backend": "cpu", "index": 0, "name": name, "memoryTotal": memory}));
    json!({"devices": devices})
}

struct Library(*mut c_void);

impl Library {
    fn open(names: &[&CStr]) -> Option<Self> {
        names.iter().find_map(|name| {
            #[cfg(unix)]
            let handle = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
            #[cfg(windows)]
            let handle = unsafe {
                use windows_sys::Win32::System::LibraryLoader::{
                    LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExA,
                };
                LoadLibraryExA(
                    name.as_ptr().cast(),
                    std::ptr::null_mut(),
                    LOAD_LIBRARY_SEARCH_SYSTEM32,
                )
            };
            (!handle.is_null()).then_some(Self(handle))
        })
    }

    unsafe fn symbol<T: Copy>(&self, name: &CStr) -> Option<T> {
        #[cfg(unix)]
        let address = unsafe { libc::dlsym(self.0, name.as_ptr()) };
        #[cfg(windows)]
        let address = unsafe {
            windows_sys::Win32::System::LibraryLoader::GetProcAddress(self.0, name.as_ptr().cast())
                .map_or(std::ptr::null_mut(), |f| f as *mut c_void)
        };
        (!address.is_null()).then(|| unsafe { std::mem::transmute_copy(&address) })
    }
}

fn cuda() -> Vec<(c_int, String, usize)> {
    let names: &[&CStr] = if cfg!(windows) {
        &[c"nvcuda.dll"]
    } else {
        &[c"libcuda.so.1", c"libcuda.so"]
    };
    let Some(lib) = Library::open(names) else {
        return Vec::new();
    };
    type Init = unsafe extern "system" fn(c_uint) -> c_int;
    type GetInt = unsafe extern "system" fn(*mut c_int) -> c_int;
    type Get = unsafe extern "system" fn(*mut c_int, c_int) -> c_int;
    type Name = unsafe extern "system" fn(*mut c_char, c_int, c_int) -> c_int;
    type Memory = unsafe extern "system" fn(*mut usize, c_int) -> c_int;
    type Attribute = unsafe extern "system" fn(*mut c_int, c_int, c_int) -> c_int;
    unsafe {
        let (
            Some(init),
            Some(version),
            Some(count),
            Some(get),
            Some(name),
            Some(memory),
            Some(attribute),
        ) = (
            lib.symbol::<Init>(c"cuInit"),
            lib.symbol::<GetInt>(c"cuDriverGetVersion"),
            lib.symbol::<GetInt>(c"cuDeviceGetCount"),
            lib.symbol::<Get>(c"cuDeviceGet"),
            lib.symbol::<Name>(c"cuDeviceGetName"),
            lib.symbol::<Memory>(c"cuDeviceTotalMem_v2"),
            lib.symbol::<Attribute>(c"cuDeviceGetAttribute"),
        )
        else {
            return Vec::new();
        };
        let mut driver = 0;
        let mut total = 0;
        if init(0) != 0 || version(&mut driver) != 0 || driver < cuda_min_driver(CUDA_VERSION) {
            return Vec::new();
        }
        if count(&mut total) != 0 {
            return Vec::new();
        }
        (0..total)
            .filter_map(|ordinal| {
                let mut device = 0;
                let mut buffer = [0 as c_char; 256];
                let mut bytes = 0;
                let (mut major, mut minor) = (0, 0);
                (get(&mut device, ordinal) == 0
                    && attribute(
                        &mut major,
                        CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MAJOR,
                        device,
                    ) == 0
                    && attribute(
                        &mut minor,
                        CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MINOR,
                        device,
                    ) == 0
                    && (major, minor) >= cuda_min_capability(CUDA_TARGETS)
                    && name(buffer.as_mut_ptr(), buffer.len() as c_int, device) == 0
                    && memory(&mut bytes, device) == 0)
                    .then(|| (ordinal, text(&buffer), bytes))
            })
            .collect()
    }
}

fn cuda_min_driver(version: &str) -> c_int {
    let major: c_int = version.trim().split('.').next().unwrap().parse().unwrap();
    major * 1000
}

fn cuda_min_capability(targets: &str) -> (c_int, c_int) {
    let arch = targets
        .trim()
        .split(';')
        .map(|target| {
            let digits = target
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(target.len());
            target[..digits].parse::<c_int>().unwrap()
        })
        .min()
        .unwrap();
    (arch / 10, arch % 10)
}

#[cfg(any(target_os = "linux", windows))]
fn rocm_supported(target: &str) -> bool {
    ROCM_TARGETS
        .trim()
        .split(';')
        .any(|supported| supported == target)
}

#[cfg(target_os = "linux")]
fn rocm() -> Vec<(usize, String, u64)> {
    let kfd = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/kfd");
    if kfd.is_err() {
        return Vec::new();
    }
    let gpus = kfd_gpus(std::path::Path::new("/sys/class/kfd/kfd/topology/nodes"));
    let hip = std::env::var("HIP_VISIBLE_DEVICES")
        .or_else(|_| std::env::var("CUDA_VISIBLE_DEVICES"))
        .ok();
    let lists = [std::env::var("ROCR_VISIBLE_DEVICES").ok(), hip];
    visible(gpus.len(), &lists)
        .into_iter()
        .enumerate()
        .filter_map(|(index, gpu)| {
            let (target, memory) = &gpus[gpu];
            rocm_supported(target).then(|| (index, target.clone(), *memory))
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn visible(count: usize, lists: &[Option<String>]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..count).collect();
    for list in lists.iter().flatten() {
        order = list
            .split(',')
            .map(|item| {
                item.trim()
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| order.get(i).copied())
            })
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default();
    }
    order
}

#[cfg(target_os = "linux")]
fn kfd_gpus(nodes: &std::path::Path) -> Vec<(String, u64)> {
    let Ok(entries) = std::fs::read_dir(nodes) else {
        return Vec::new();
    };
    let mut ids: Vec<u32> = entries
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
        .collect();
    ids.sort_unstable();
    ids.into_iter()
        .filter_map(|id| {
            let node = nodes.join(id.to_string());
            let version = kfd_property(&node.join("properties"), "gfx_target_version")?;
            (version != 0).then(|| {
                let memory = std::fs::read_dir(node.join("mem_banks"))
                    .into_iter()
                    .flatten()
                    .filter_map(|bank| {
                        kfd_property(&bank.ok()?.path().join("properties"), "size_in_bytes")
                    })
                    .sum();
                (gfx_target(version), memory)
            })
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn kfd_property(path: &std::path::Path, key: &str) -> Option<u64> {
    std::fs::read_to_string(path)
        .ok()?
        .lines()
        .find_map(|line| {
            line.strip_prefix(key)?
                .strip_prefix(' ')?
                .trim()
                .parse()
                .ok()
        })
}

#[cfg(target_os = "linux")]
fn gfx_target(version: u64) -> String {
    format!(
        "gfx{}{:x}{:x}",
        version / 10000,
        version / 100 % 100,
        version % 100
    )
}

#[cfg(windows)]
fn rocm() -> Vec<(usize, String, u64)> {
    let Some(lib) = Library::open(&[c"amdhip64_7.dll"]) else {
        return Vec::new();
    };
    type Init = unsafe extern "C" fn(c_uint) -> c_int;
    type Count = unsafe extern "C" fn(*mut c_int) -> c_int;
    type Name = unsafe extern "C" fn(*mut c_char, c_int, c_int) -> c_int;
    type Memory = unsafe extern "C" fn(*mut usize, c_int) -> c_int;
    type Properties = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
    unsafe {
        let (Some(init), Some(count), Some(name), Some(memory), Some(properties)) = (
            lib.symbol::<Init>(c"hipInit"),
            lib.symbol::<Count>(c"hipGetDeviceCount"),
            lib.symbol::<Name>(c"hipDeviceGetName"),
            lib.symbol::<Memory>(c"hipDeviceTotalMem"),
            lib.symbol::<Properties>(c"hipGetDevicePropertiesR0600"),
        ) else {
            return Vec::new();
        };
        let mut total = 0;
        if init(0) != 0 || count(&mut total) != 0 {
            return Vec::new();
        }
        (0..total)
            .filter_map(|ordinal| {
                let mut props = [0u64; 1024];
                let mut buffer = [0 as c_char; 256];
                let mut bytes = 0;
                if properties(props.as_mut_ptr().cast(), ordinal) != 0 {
                    return None;
                }
                let props: &[u8] = std::slice::from_raw_parts(props.as_ptr().cast(), 8192);
                let arch =
                    text(&props[HIP_PROPERTIES_GCN_ARCH_NAME..HIP_PROPERTIES_GCN_ARCH_NAME + 256]);
                let target = arch.split(':').next().unwrap_or_default();
                (rocm_supported(target)
                    && name(buffer.as_mut_ptr(), buffer.len() as c_int, ordinal) == 0
                    && memory(&mut bytes, ordinal) == 0)
                    .then(|| (ordinal as usize, text(&buffer), bytes as u64))
            })
            .collect()
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
fn rocm() -> Vec<(usize, String, u64)> {
    Vec::new()
}

#[cfg(target_os = "macos")]
fn sysctl<T: Copy>(name: &CStr, value: &mut T) -> bool {
    let mut size = std::mem::size_of::<T>();
    let pointer = (value as *mut T).cast();
    unsafe { libc::sysctlbyname(name.as_ptr(), pointer, &mut size, std::ptr::null_mut(), 0) == 0 }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn metal() -> Option<(String, u64)> {
    let mut brand = [0 as c_char; 256];
    let mut memory = 0u64;
    (sysctl(c"machdep.cpu.brand_string", &mut brand) && sysctl(c"hw.memsize", &mut memory))
        .then(|| (text(&brand), memory))
}

#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
fn metal() -> Option<(String, u64)> {
    None
}

/// The name and memory ggml-cpu gives the CPU.
fn cpu() -> (String, u64) {
    let name = cpu_name()
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "CPU".into());
    (name, cpu_memory())
}

#[cfg(target_os = "linux")]
fn cpu_name() -> Option<String> {
    cpuinfo_model(&std::fs::read_to_string("/proc/cpuinfo").ok()?).map(String::from)
}

#[cfg(target_os = "linux")]
fn cpuinfo_model(cpuinfo: &str) -> Option<&str> {
    cpuinfo
        .lines()
        .find(|line| line.starts_with("model name"))?
        .split_once(':')
        .map(|(_, model)| model)
}

#[cfg(target_os = "macos")]
fn cpu_name() -> Option<String> {
    let mut brand = [0 as c_char; 256];
    sysctl(c"machdep.cpu.brand_string", &mut brand).then(|| text(&brand))
}

#[cfg(windows)]
fn cpu_name() -> Option<String> {
    use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueA};
    let mut buffer = [0u8; 256];
    let mut size = buffer.len() as u32;
    let status = unsafe {
        RegGetValueA(
            HKEY_LOCAL_MACHINE,
            c"HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0"
                .as_ptr()
                .cast(),
            c"ProcessorNameString".as_ptr().cast(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            buffer.as_mut_ptr().cast(),
            &mut size,
        )
    };
    (status == 0).then(|| text(&buffer))
}

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
fn cpu_name() -> Option<String> {
    None
}

#[cfg(unix)]
fn cpu_memory() -> u64 {
    let (pages, size) = unsafe {
        (
            libc::sysconf(libc::_SC_PHYS_PAGES),
            libc::sysconf(libc::_SC_PAGE_SIZE),
        )
    };
    (pages.max(0) as u64) * (size.max(0) as u64)
}

#[cfg(windows)]
fn cpu_memory() -> u64 {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    status.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        return 0;
    }
    status.ullTotalPhys
}

#[repr(C)]
struct ApplicationInfo {
    s_type: u32,
    next: *const c_void,
    application_name: *const c_char,
    application_version: u32,
    engine_name: *const c_char,
    engine_version: u32,
    api_version: u32,
}

#[repr(C)]
struct InstanceCreateInfo {
    s_type: u32,
    next: *const c_void,
    flags: u32,
    application_info: *const ApplicationInfo,
    layer_count: u32,
    layers: *const *const c_char,
    extension_count: u32,
    extensions: *const *const c_char,
}

#[repr(C)]
struct Features2 {
    s_type: u32,
    next: *mut c_void,
    features: [u32; 55],
}

#[repr(C)]
struct Vulkan11Features {
    s_type: u32,
    next: *mut c_void,
    storage_buffer_16_bit_access: u32,
    rest: [u32; 11],
}

#[repr(C)]
struct Properties2 {
    s_type: u32,
    next: *mut c_void,
    properties: [u64; 128],
}

#[repr(C)]
struct DriverProperties {
    s_type: u32,
    next: *mut c_void,
    driver_id: u32,
    rest: [u8; 516],
}

#[repr(C)]
struct IdProperties {
    s_type: u32,
    next: *mut c_void,
    device_uuid: [u8; 16],
    driver_uuid: [u8; 16],
    device_luid: [u8; 8],
    device_node_mask: u32,
    device_luid_valid: u32,
}

#[repr(C)]
struct MemoryHeap {
    size: u64,
    flags: u32,
}

#[repr(C)]
struct MemoryProperties {
    type_count: u32,
    types: [[u32; 2]; 32],
    heap_count: u32,
    heaps: [MemoryHeap; 16],
}

/// The memory ggml-vulkan gives a device: every heap of an integrated GPU, else the device-local ones.
fn vulkan_memory(kind: u32, heaps: &[MemoryHeap]) -> u64 {
    heaps
        .iter()
        .filter(|heap| {
            kind == VK_DEVICE_TYPE_INTEGRATED_GPU
                || heap.flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT != 0
        })
        .map(|heap| heap.size)
        .sum()
}

struct VulkanDevice {
    kind: u32,
    supported: bool,
    vendor: u32,
    driver: u32,
    uuid: [u8; 16],
    luid: Option<[u8; 8]>,
}

/// The physical devices ggml-vulkan uses without `GGML_VK_VISIBLE_DEVICES`, in its order:
/// GPUs with 16-bit storage buffers, one per UUID or LUID, else the first device not a CPU.
fn vulkan_selection(devices: &[VulkanDevice]) -> Vec<usize> {
    let mut selected: Vec<usize> = Vec::new();
    for (i, device) in devices.iter().enumerate() {
        let gpu = matches!(
            device.kind,
            VK_DEVICE_TYPE_INTEGRATED_GPU | VK_DEVICE_TYPE_DISCRETE_GPU
        );
        if !gpu || !device.supported {
            continue;
        }
        let same = selected.iter().position(|&k| {
            let old = &devices[k];
            let same_id = old.uuid == device.uuid
                || matches!((old.luid, device.luid), (Some(a), Some(b)) if a == b);
            same_id
                && !(old.driver == VK_DRIVER_ID_MOLTENVK && device.driver == VK_DRIVER_ID_MOLTENVK)
        });
        match same {
            None => selected.push(i),
            Some(at) => {
                let old = &devices[selected[at]];
                if vulkan_driver_priority(old.vendor, device.driver)
                    < vulkan_driver_priority(old.vendor, old.driver)
                {
                    selected.remove(at);
                    selected.push(i);
                }
            }
        }
    }
    if selected.is_empty() {
        selected.extend(devices.iter().position(|d| d.kind != VK_DEVICE_TYPE_CPU));
    }
    selected
}

fn vulkan_driver_priority(vendor: u32, driver: u32) -> u32 {
    match (vendor, driver) {
        (_, VK_DRIVER_ID_MESA_DOZEN) => 100,
        (VK_VENDOR_ID_AMD, VK_DRIVER_ID_MESA_RADV)
        | (VK_VENDOR_ID_INTEL, VK_DRIVER_ID_INTEL_OPEN_SOURCE_MESA)
        | (VK_VENDOR_ID_NVIDIA, VK_DRIVER_ID_NVIDIA_PROPRIETARY)
        | (VK_VENDOR_ID_QUALCOMM, VK_DRIVER_ID_QUALCOMM_PROPRIETARY) => 1,
        (VK_VENDOR_ID_AMD, VK_DRIVER_ID_AMD_OPEN_SOURCE)
        | (VK_VENDOR_ID_INTEL, VK_DRIVER_ID_INTEL_PROPRIETARY_WINDOWS)
        | (VK_VENDOR_ID_NVIDIA, VK_DRIVER_ID_MESA_NVK)
        | (VK_VENDOR_ID_QUALCOMM, VK_DRIVER_ID_MESA_TURNIP) => 2,
        (VK_VENDOR_ID_AMD, VK_DRIVER_ID_AMD_PROPRIETARY) => 3,
        _ => u32::MAX,
    }
}

/// The Vulkan devices ggen can run, with their indices among the devices ggml-vulkan uses.
fn vulkan() -> Vec<(usize, String, u64)> {
    if cfg!(target_os = "macos") {
        return Vec::new();
    }
    let names: &[&CStr] = if cfg!(windows) {
        &[c"vulkan-1.dll"]
    } else {
        &[c"libvulkan.so.1", c"libvulkan.so"]
    };
    let Some(lib) = Library::open(names) else {
        return Vec::new();
    };
    type Create =
        unsafe extern "system" fn(*const InstanceCreateInfo, *const c_void, *mut usize) -> c_int;
    type Enumerate = unsafe extern "system" fn(usize, *mut u32, *mut usize) -> c_int;
    type Properties = unsafe extern "system" fn(usize, *mut Properties2);
    type Features = unsafe extern "system" fn(usize, *mut Features2);
    type Memory = unsafe extern "system" fn(usize, *mut MemoryProperties);
    type Destroy = unsafe extern "system" fn(usize, *const c_void);
    unsafe {
        let (
            Some(create),
            Some(enumerate),
            Some(properties),
            Some(features),
            Some(memory),
            Some(destroy),
        ) = (
            lib.symbol::<Create>(c"vkCreateInstance"),
            lib.symbol::<Enumerate>(c"vkEnumeratePhysicalDevices"),
            lib.symbol::<Properties>(c"vkGetPhysicalDeviceProperties2"),
            lib.symbol::<Features>(c"vkGetPhysicalDeviceFeatures2"),
            lib.symbol::<Memory>(c"vkGetPhysicalDeviceMemoryProperties"),
            lib.symbol::<Destroy>(c"vkDestroyInstance"),
        )
        else {
            return Vec::new();
        };
        let application = ApplicationInfo {
            s_type: 0,
            next: std::ptr::null(),
            application_name: c"ggen".as_ptr(),
            application_version: 0,
            engine_name: std::ptr::null(),
            engine_version: 0,
            api_version: VK_API_1_2,
        };
        let info = InstanceCreateInfo {
            s_type: 1,
            next: std::ptr::null(),
            flags: 0,
            application_info: &application,
            layer_count: 0,
            layers: std::ptr::null(),
            extension_count: 0,
            extensions: std::ptr::null(),
        };
        let mut instance = 0;
        if create(&info, std::ptr::null(), &mut instance) != 0 {
            return Vec::new();
        }
        let mut count = 0;
        let mut handles = Vec::new();
        if enumerate(instance, &mut count, std::ptr::null_mut()) == 0 {
            handles.resize(count as usize, 0);
            if enumerate(instance, &mut count, handles.as_mut_ptr()) != 0 {
                handles.clear();
            }
            handles.truncate(count as usize);
        }
        let visible = std::env::var("GGML_VK_VISIBLE_DEVICES").ok().map(|list| {
            list.split([',', ' '])
                .filter(|item| !item.is_empty())
                .map(|item| item.parse::<usize>().ok().filter(|&i| i < handles.len()))
                .collect::<Option<Vec<_>>>()
                .unwrap_or_default()
        });
        let (devices, details): (Vec<_>, Vec<_>) = handles
            .iter()
            .map(|&handle| {
                let mut id = IdProperties {
                    s_type: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES,
                    next: std::ptr::null_mut(),
                    device_uuid: [0; 16],
                    driver_uuid: [0; 16],
                    device_luid: [0; 8],
                    device_node_mask: 0,
                    device_luid_valid: 0,
                };
                let mut driver = DriverProperties {
                    s_type: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRIVER_PROPERTIES,
                    next: (&raw mut id).cast(),
                    driver_id: 0,
                    rest: [0; 516],
                };
                let mut props = Properties2 {
                    s_type: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2,
                    next: (&raw mut driver).cast(),
                    properties: [0; 128],
                };
                properties(handle, &mut props);
                let bytes: &[u8] =
                    std::slice::from_raw_parts(props.properties.as_ptr().cast(), 276);
                let field = |offset: usize| {
                    u32::from_ne_bytes(bytes[offset..offset + 4].try_into().unwrap())
                };
                let supported = {
                    let mut vk11 = Vulkan11Features {
                        s_type: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES,
                        next: std::ptr::null_mut(),
                        storage_buffer_16_bit_access: 0,
                        rest: [0; 11],
                    };
                    let mut all = Features2 {
                        s_type: VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2,
                        next: (&raw mut vk11).cast(),
                        features: [0; 55],
                    };
                    features(handle, &mut all);
                    vk11.storage_buffer_16_bit_access != 0
                };
                let device = VulkanDevice {
                    kind: field(16),
                    supported,
                    vendor: field(8),
                    driver: driver.driver_id,
                    uuid: id.device_uuid,
                    luid: (id.device_luid_valid != 0).then_some(id.device_luid),
                };
                let mut heaps: MemoryProperties = std::mem::zeroed();
                memory(handle, &mut heaps);
                let count = (heaps.heap_count as usize).min(heaps.heaps.len());
                let total = vulkan_memory(device.kind, &heaps.heaps[..count]);
                (device, (field(0), text(&bytes[20..276]), total))
            })
            .unzip();
        destroy(instance, std::ptr::null());
        visible
            .unwrap_or_else(|| vulkan_selection(&devices))
            .into_iter()
            .enumerate()
            .filter_map(|(index, k)| {
                let (api, name, total) = &details[k];
                (*api >= VK_API_1_2 && devices[k].supported).then(|| (index, name.clone(), *total))
            })
            .collect()
    }
}

fn text<T: Copy + Into<i16>>(bytes: &[T]) -> String {
    let bytes: Vec<u8> = bytes
        .iter()
        .map(|&b| b.into() as u8)
        .take_while(|&b| b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuda_minimums_follow_the_release_toolkit_and_targets() {
        assert_eq!(cuda_min_driver("12.8.1\n"), 12000);
        assert_eq!(cuda_min_driver("13.0.2\r\n"), 13000);
        assert_eq!(cuda_min_capability("80-real;75-real;120\n"), (7, 5));
        assert_eq!(cuda_min_capability("120"), (12, 0));
        assert_eq!(cuda_min_capability("120a-real;100f"), (10, 0));
        cuda_min_driver(CUDA_VERSION);
        cuda_min_capability(CUDA_TARGETS);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cpu_names_come_from_the_first_model_name() {
        let cpuinfo = "processor\t: 0\nvendor_id\t: AuthenticAMD\nmodel name\t:  AMD Ryzen 9 \n\nprocessor\t: 1\nmodel name\t: other\n";
        assert_eq!(cpuinfo_model(cpuinfo).map(str::trim), Some("AMD Ryzen 9"));
        assert_eq!(cpuinfo_model("processor\t: 0\nBogoMIPS\t: 48.00\n"), None);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn gfx_targets_decode_kfd_versions() {
        assert_eq!(gfx_target(110501), "gfx1151");
        assert_eq!(gfx_target(120001), "gfx1201");
        assert_eq!(gfx_target(90010), "gfx90a");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn kfd_gpus_skip_cpu_nodes_in_node_order() {
        use std::fs;

        let dir = tempfile::tempdir().unwrap();
        let node = |id: &str, version: u64, banks: &[u64]| {
            let path = dir.path().join(id);
            fs::create_dir_all(&path).unwrap();
            fs::write(
                path.join("properties"),
                format!("cpu_cores_count 0\ngfx_target_version {version}\nsimd_count 80\n"),
            )
            .unwrap();
            for (bank, size) in banks.iter().enumerate() {
                let bank = path.join("mem_banks").join(bank.to_string());
                fs::create_dir_all(&bank).unwrap();
                fs::write(
                    bank.join("properties"),
                    format!("heap_type 1\nsize_in_bytes {size}\n"),
                )
                .unwrap();
            }
        };
        node("0", 0, &[]);
        node("1", 110501, &[1024, 2048]);
        node("10", 100300, &[]);
        node("2", 120001, &[4096]);
        assert_eq!(
            kfd_gpus(dir.path()),
            [
                ("gfx1151".to_string(), 3072),
                ("gfx1201".to_string(), 4096),
                ("gfx1030".to_string(), 0),
            ]
        );
    }

    #[cfg(any(target_os = "linux", windows))]
    #[test]
    fn rocm_devices_are_those_the_release_targets() {
        assert!(rocm_supported("gfx1151"));
        assert!(!rocm_supported("gfx1030"));
        assert!(!rocm_supported("gfx115"));
    }

    #[test]
    fn device_names_end_at_the_first_nul() {
        assert_eq!(text(b"Radeon\0garbage"), "Radeon");
        assert_eq!(text(b"Arc"), "Arc");
        assert_eq!(text::<u8>(&[]), "");
    }

    #[test]
    fn vulkan_selection_follows_ggml() {
        let device = |kind, supported, vendor, driver, uuid: u8, luid: Option<u8>| VulkanDevice {
            kind,
            supported,
            vendor,
            driver,
            uuid: [uuid; 16],
            luid: luid.map(|luid| [luid; 8]),
        };
        let (discrete, integrated, virtual_gpu) = (
            VK_DEVICE_TYPE_DISCRETE_GPU,
            VK_DEVICE_TYPE_INTEGRATED_GPU,
            3,
        );
        let cpu = device(VK_DEVICE_TYPE_CPU, true, 0, 13, 0, None);
        assert_eq!(
            vulkan_selection(&[
                cpu,
                device(discrete, true, VK_VENDOR_ID_NVIDIA, 4, 1, None),
                device(integrated, false, VK_VENDOR_ID_INTEL, 6, 2, None),
                device(integrated, true, VK_VENDOR_ID_INTEL, 6, 3, None),
            ]),
            [1, 3]
        );
        let amd = |driver, uuid| device(discrete, true, VK_VENDOR_ID_AMD, driver, uuid, None);
        assert_eq!(
            vulkan_selection(&[
                amd(VK_DRIVER_ID_AMD_OPEN_SOURCE, 1),
                amd(VK_DRIVER_ID_MESA_RADV, 2),
                amd(VK_DRIVER_ID_MESA_RADV, 1),
            ]),
            [1, 2]
        );
        let nvidia =
            |driver, uuid, luid| device(discrete, true, VK_VENDOR_ID_NVIDIA, driver, uuid, luid);
        assert_eq!(
            vulkan_selection(&[
                nvidia(VK_DRIVER_ID_NVIDIA_PROPRIETARY, 1, Some(7)),
                nvidia(VK_DRIVER_ID_MESA_NVK, 2, Some(7)),
                nvidia(VK_DRIVER_ID_MESA_DOZEN, 1, None),
            ]),
            [0]
        );
        let molten = |uuid| device(integrated, true, 0x106b, VK_DRIVER_ID_MOLTENVK, uuid, None);
        assert_eq!(vulkan_selection(&[molten(1), molten(1)]), [0, 1]);
        assert_eq!(
            vulkan_selection(&[
                device(VK_DEVICE_TYPE_CPU, true, 0, 13, 0, None),
                device(virtual_gpu, true, 0, 0, 1, None),
                device(discrete, false, VK_VENDOR_ID_AMD, 3, 2, None),
            ]),
            [1]
        );
        assert_eq!(
            vulkan_selection(&[device(VK_DEVICE_TYPE_CPU, true, 0, 13, 0, None)]),
            [] as [usize; 0]
        );
    }

    #[test]
    fn vulkan_memory_follows_ggml() {
        let heaps = [
            MemoryHeap {
                size: 8,
                flags: VK_MEMORY_HEAP_DEVICE_LOCAL_BIT,
            },
            MemoryHeap { size: 32, flags: 0 },
            MemoryHeap {
                size: 2,
                flags: VK_MEMORY_HEAP_DEVICE_LOCAL_BIT,
            },
        ];
        assert_eq!(vulkan_memory(VK_DEVICE_TYPE_DISCRETE_GPU, &heaps), 10);
        assert_eq!(vulkan_memory(VK_DEVICE_TYPE_INTEGRATED_GPU, &heaps), 42);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn visible_devices_apply_rocr_then_hip_lists() {
        let list = |value: &str| Some(value.to_string());
        assert_eq!(visible(3, &[None, None]), [0, 1, 2]);
        assert_eq!(visible(3, &[list("2,0"), None]), [2, 0]);
        assert_eq!(visible(3, &[list("2,0"), list("1")]), [0]);
        assert_eq!(visible(3, &[None, list("")]), [] as [usize; 0]);
        assert_eq!(visible(3, &[list("GPU-1234"), None]), [] as [usize; 0]);
        assert_eq!(visible(3, &[list("0,3"), None]), [] as [usize; 0]);
    }
}
