//! curado opened from its disk image installs itself (ADR-061). The installer is another program of this
//! same bundle, `curado-installer`, because its window is the suite's `Nu9veStage`, in Swift. curado
//! becomes it before Tauri starts, so nothing of the person's is read or written; when there is nothing
//! to install, the installer becomes curado again with `--no-install`.
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::path::Path;

/// `demo`, or a folder to install in, for a test. The installer reads it too.
const VARIABLE: &str = "CURADO_INSTALLER";
const NO_INSTALL: &str = "--no-install";

/// Returns when curado has to open: installed, without the installer beside it, or told not to install.
pub fn hand_over() {
    let Ok(curado) = std::env::current_exe() else {
        return;
    };
    let installer = curado.with_file_name("curado-installer");
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let asked = std::env::var_os(VARIABLE).is_some();
    if offers(&arguments, asked, || read_only(&curado)) && installer.is_file() {
        // It only comes back if it could not start: then curado opens, as it always did.
        let error = std::process::Command::new(installer).args(arguments).exec();
        eprintln!("curado-installer: {error}");
    }
}

fn offers(arguments: &[impl AsRef<OsStr>], asked: bool, read_only: impl Fn() -> bool) -> bool {
    !arguments.iter().any(|a| a.as_ref() == NO_INSTALL) && (asked || read_only())
}

/// A disk image, or the place where macOS runs a download that nobody moved.
fn read_only(path: &Path) -> bool {
    let Ok(path) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    let mut volume = std::mem::MaybeUninit::<libc::statfs>::uninit();
    // SAFETY: `path` ends in NUL and `volume` has room for what statfs writes; it is read only on success.
    unsafe {
        libc::statfs(path.as_ptr(), volume.as_mut_ptr()) == 0
            && volume.assume_init().f_flags & libc::MNT_RDONLY as u32 != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_read_only_volume_or_the_variable_offers_it() {
        let none: [&str; 0] = [];
        assert!(offers(&none, false, || true));
        assert!(!offers(&none, false, || false));
        assert!(offers(&none, true, || false));
        assert!(!offers(&[NO_INSTALL], true, || true));
    }

    #[test]
    fn this_checkout_is_not_a_disk_image() {
        assert!(!read_only(&std::env::current_exe().unwrap()));
        assert!(!read_only(Path::new("/nowhere")));
        // The system's volume is sealed.
        assert!(read_only(Path::new("/System")));
    }
}
