//! The system "choose a folder" dialog. It runs on its own thread (the dialog blocks), and
//! only one can be open at a time. The chosen path is handed to `done` as plain text; the
//! caller must still validate it.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::PWSTR;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, SIGDN_FILESYSPATH};

static OPEN: AtomicBool = AtomicBool::new(false);

/// Opens the dialog; false when one is already open. `done` gets the folder, or `None` when
/// the user cancelled or the dialog failed.
pub fn pick(done: impl FnOnce(Option<PathBuf>) + Send + 'static) -> bool {
    if OPEN.swap(true, Ordering::AcqRel) {
        return false;
    }
    std::thread::spawn(move || {
        let chosen = ask();
        OPEN.store(false, Ordering::Release);
        done(chosen);
    });
    true
}

fn ask() -> Option<PathBuf> {
    // SAFETY: COM is started and stopped on this thread only, around the dialog.
    unsafe {
        let started = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let chosen = show_dialog();
        if started {
            CoUninitialize();
        }
        chosen
    }
}

unsafe fn show_dialog() -> Option<PathBuf> {
    let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
    dialog.SetOptions(dialog.GetOptions().ok()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST).ok()?;
    dialog.Show(None).ok()?;
    let name: PWSTR = dialog.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
    let path = name.to_string().ok().map(PathBuf::from);
    CoTaskMemFree(Some(name.0.cast()));
    path
}
