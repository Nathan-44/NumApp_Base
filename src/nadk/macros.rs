macro_rules! configure_app {
    ($app_name: expr, $app_name_size: expr, $icon_path: expr, $icon_size: expr) => {
        #[used]
        #[cfg(target_os = "none")]
        #[unsafe(link_section = ".rodata.eadk_app_name")]
        #[cfg(feature = "epsilon")]
        pub static EADK_APP_NAME: [u8; $app_name_size] = *$app_name;

        #[used]
        #[cfg(target_os = "none")]
        #[unsafe(link_section = ".rodata.eadk_api_level")]
        #[cfg(feature = "epsilon")]
        pub static EADK_APP_API_LEVEL: u32 = 0;

        #[used]
        #[cfg(target_os = "none")]
        #[unsafe(link_section = ".rodata.eadk_app_icon")]
        #[cfg(feature = "epsilon")]
        pub static EADK_APP_ICON: [u8; $icon_size] = *include_bytes!($icon_path);
    };
}

macro_rules! setup_allocator {
    () => {
        #[allow(unused_imports)]
        #[cfg(target_os = "none")]
        use cortex_m;

        #[cfg(target_os = "none")]
        use embedded_alloc::LlffHeap as Heap;

        #[global_allocator]
        #[cfg(target_os = "none")]
        static HEAP: Heap = Heap::empty();

        #[cfg(target_os = "none")]
        extern crate alloc;
    };
}

macro_rules! init_heap {
    () => {
        #[cfg(target_os = "none")]
        {
            unsafe { HEAP.init(nadk::adresses::heap_start(), nadk::adresses::heap_size()) }
        }
    };
}

/// Conditional import. Only import the crate if the target is the calculator.
macro_rules! calc_use {
    ($crate_name: path) => {
        #[cfg(target_os = "none")]
        use $crate_name;
    };
}

/// Conditional import. Only import the crate if the target is the simulator.
macro_rules! sim_use {
    ($crate_name: path) => {
        #[cfg(not(target_os = "none"))]
        use $crate_name;
    };
}

macro_rules! use_extern_data {
    () => {
        // Definition des signes
        /* En C:
        extern const char* eadk_external_data;
        extern size_t eadk_external_data_size;
        */
        #[cfg(all(target_os = "none", feature = "epsilon"))]
        unsafe extern "C" {
            static eadk_external_data: *const u8;
            static eadk_external_data_size: usize;
        }

        // Fichier fourni au téléversement, ou None s'il est absent/vide.
        #[cfg(all(target_os = "none", feature = "epsilon"))]
        pub fn external_data() -> Option<&'static [u8]> {
            unsafe {
                let ptr = core::ptr::read_volatile(&raw const eadk_external_data);
                let len = core::ptr::read_volatile(&raw const eadk_external_data_size);
                if ptr.is_null() || len == 0 {
                    None
                } else {
                    Some(core::slice::from_raw_parts(ptr, len))
                }
            }
        }

        // Simulateur / Upsilon : pas de données externes, on ne bloque pas.
        #[cfg(not(all(target_os = "none", feature = "epsilon")))]
        pub fn external_data() -> Option<&'static [u8]> {
            Some(&[])
        }
    };
}

