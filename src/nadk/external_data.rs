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

// On récupère les données
#[cfg(all(target_os = "none", feature = "epsilon"))]
pub fn get_external_data() -> Option<&'static [u8]> {
    unsafe {
        // On récupère la position des données et le nombre d'octet de données externe
        let ptr = core::ptr::read_volatile(&raw const eadk_external_data);
        let len = core::ptr::read_volatile(&raw const eadk_external_data_size);

        // On les renvoies si elles existent, None sinon
        if ptr.is_null() || len == 0 {
            None
        } else {
            Some(core::slice::from_raw_parts(ptr, len))
        }
    }
}

// Simulateur / Upsilon : pas de données externes, on s'adapte.
#[cfg(not(all(target_os = "none", feature = "epsilon")))]
pub fn get_external_data() -> Option<&'static [u8]> {
    Some(&[])
}