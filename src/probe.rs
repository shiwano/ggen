use serde_json::{Value, json};
use std::ffi::{CStr, c_char, c_int, c_uint, c_void};

const CUDA_MIN_DRIVER: c_int = 12000;
const CUDA_MIN_CAPABILITY: (c_int, c_int) = (7, 5);
const CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MAJOR: c_int = 75;
const CU_DEVICE_ATTRIBUTE_COMPUTE_CAPABILITY_MINOR: c_int = 76;
const VK_API_1_2: u32 = (1 << 22) | (2 << 12);
const VK_DEVICE_TYPE_INTEGRATED_GPU: u32 = 1;
const VK_DEVICE_TYPE_DISCRETE_GPU: u32 = 2;
const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES: u32 = 49;
const VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2: u32 = 1000059000;

pub fn devices() -> Value {
    let mut devices = Vec::new();
    for (index, name, memory) in cuda() {
        devices
            .push(json!({"backend": "cuda", "index": index, "name": name, "memoryTotal": memory}));
    }
    if let Some((name, memory)) = metal() {
        devices.push(json!({"backend": "metal", "index": 0, "name": name, "memoryTotal": memory}));
    }
    for (index, name) in vulkan().into_iter().enumerate() {
        devices.push(json!({"backend": "vulkan", "index": index, "name": name}));
    }
    devices.push(json!({"backend": "cpu", "index": 0, "name": "CPU"}));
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
        if init(0) != 0 || version(&mut driver) != 0 || driver < CUDA_MIN_DRIVER {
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
                    && (major, minor) >= CUDA_MIN_CAPABILITY
                    && name(buffer.as_mut_ptr(), buffer.len() as c_int, device) == 0
                    && memory(&mut bytes, device) == 0)
                    .then(|| (ordinal, text(&buffer), bytes))
            })
            .collect()
    }
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
fn metal() -> Option<(String, u64)> {
    fn sysctl<T: Copy>(name: &CStr, value: &mut T) -> bool {
        let mut size = std::mem::size_of::<T>();
        let pointer = (value as *mut T).cast();
        unsafe {
            libc::sysctlbyname(name.as_ptr(), pointer, &mut size, std::ptr::null_mut(), 0) == 0
        }
    }
    let mut brand = [0 as c_char; 256];
    let mut memory = 0u64;
    (sysctl(c"machdep.cpu.brand_string", &mut brand) && sysctl(c"hw.memsize", &mut memory))
        .then(|| (text(&brand), memory))
}

#[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
fn metal() -> Option<(String, u64)> {
    None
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

fn vulkan() -> Vec<String> {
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
    type Properties = unsafe extern "system" fn(usize, *mut u8);
    type Features = unsafe extern "system" fn(usize, *mut Features2);
    type Destroy = unsafe extern "system" fn(usize, *const c_void);
    unsafe {
        let (Some(create), Some(enumerate), Some(properties), Some(features), Some(destroy)) = (
            lib.symbol::<Create>(c"vkCreateInstance"),
            lib.symbol::<Enumerate>(c"vkEnumeratePhysicalDevices"),
            lib.symbol::<Properties>(c"vkGetPhysicalDeviceProperties"),
            lib.symbol::<Features>(c"vkGetPhysicalDeviceFeatures2"),
            lib.symbol::<Destroy>(c"vkDestroyInstance"),
        ) else {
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
        let listed = visible.is_some();
        let order = visible.unwrap_or_else(|| (0..handles.len()).collect());
        let names = order
            .into_iter()
            .filter_map(|index| {
                let handle = handles[index];
                let mut buffer = [0u64; 256];
                properties(handle, buffer.as_mut_ptr().cast());
                let bytes: &[u8] = std::slice::from_raw_parts(buffer.as_ptr().cast(), 276);
                let field = |offset: usize| {
                    u32::from_ne_bytes(bytes[offset..offset + 4].try_into().unwrap())
                };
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
                let gpu = matches!(
                    field(16),
                    VK_DEVICE_TYPE_INTEGRATED_GPU | VK_DEVICE_TYPE_DISCRETE_GPU
                );
                let usable = (listed || gpu) && {
                    features(handle, &mut all);
                    vk11.storage_buffer_16_bit_access != 0
                };
                (field(0) >= VK_API_1_2 && usable).then(|| text(&bytes[20..276]))
            })
            .collect();
        destroy(instance, std::ptr::null());
        names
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
