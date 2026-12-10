// Whether flipfile runs as the Microsoft Store (MSIX) package. The Store installs and
// updates the app itself, and its policy forbids a packaged app updating itself, so the
// in-app updater (tray, Workshop, startup check) stays out of the way there.

/// True when the app runs with a package identity, which only the MSIX install has
#[cfg(windows)]
pub fn is_store_install() -> bool {
    use windows::Win32::Foundation::APPMODEL_ERROR_NO_PACKAGE;
    use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;

    let mut len = 0u32;
    // With no buffer this only asks for the name's length: "insufficient buffer" when
    // packaged, "no package" when installed any other way (NSIS, MSI, portable)
    let result = unsafe { GetCurrentPackageFullName(&mut len, None) };
    result != APPMODEL_ERROR_NO_PACKAGE
}

#[cfg(not(windows))]
pub fn is_store_install() -> bool {
    false
}

#[tauri::command]
pub fn store_install() -> bool {
    is_store_install()
}
