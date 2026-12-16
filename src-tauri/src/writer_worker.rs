//! ABI C stable de LibreOfficeKit. Seul le processus éphémère studydesk-writer charge
//! les bibliothèques. Voir include/LibreOfficeKit/LibreOfficeKit.h (MPL-2.0).
use libloading::Library;
use std::ffi::{CString, c_char, c_int};
mod writer_paths;
use writer_paths::{library, program};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = if worker(&args).is_some() { 0 } else { 1 };
    // Éviter les finaliseurs globaux concurrents d’UNO dans ce processus dédié.
    unsafe { libc::_exit(code) }
}

// Seuls les préfixes stables des deux tables de fonctions sont nécessaires.
#[repr(C)]
struct Handle<T> {
    class: *const T,
}
type Office = Handle<OfficeApi>;
type Document = Handle<DocumentApi>;
type Init = unsafe extern "C" fn(*const c_char, *const c_char) -> *mut Office;

#[repr(C)]
struct OfficeApi {
    size: usize,
    destroy: unsafe extern "C" fn(*mut Office),
    load: unsafe extern "C" fn(*mut Office, *const c_char) -> *mut Document,
}
#[repr(C)]
struct DocumentApi {
    size: usize,
    destroy: unsafe extern "C" fn(*mut Document),
    save: unsafe extern "C" fn(*mut Document, *const c_char, *const c_char, *const c_char) -> c_int,
}

// Le premier champ nSize de chaque table annonce la taille disponible.
unsafe fn checked<T>(handle: *mut Handle<T>) -> Option<*const T> {
    let class = unsafe { handle.as_ref()? }.class;
    let size = unsafe { *class.cast::<usize>().as_ref()? };
    (size >= size_of::<T>()).then_some(class)
}

fn worker(args: &[String]) -> Option<()> {
    let [profile, source, dest, format] = args else {
        return None;
    };
    if !matches!(format.as_str(), "pdf" | "odt" | "docx" | "html" | "fodt")
        || ![profile, source, dest]
            .iter()
            .all(|u| u.starts_with("file:///"))
    {
        return None;
    }
    let dir = program(&std::env::current_exe().ok()?).ok()?;
    let path = library(&dir).ok()?;
    let dir = CString::new(dir.to_str()?).ok()?;
    let profile = CString::new(profile.as_str()).ok()?;
    let source = CString::new(source.as_str()).ok()?;
    let dest = CString::new(dest.as_str()).ok()?;
    let format = CString::new(format.as_str()).ok()?;

    // SAFETY: bibliothèque fournie par le paquet, ABI hook_2, tables bornées
    // par nSize. Les chaînes et le module restent vivants jusqu'à la fin des
    // appels synchrones. Aucun objet ni pointeur ne quitte le processus.
    unsafe {
        // Ne pas décharger le module avant la fin des threads internes.
        let module = std::mem::ManuallyDrop::new(Library::new(path).ok()?);
        let init = module.get::<Init>(b"libreofficekit_hook_2\0").ok()?;
        let office = init(dir.as_ptr(), profile.as_ptr());
        let api = checked(office)?;
        let doc = ((*api).load)(office, source.as_ptr());
        let document = checked(doc)?;
        let ok = ((*document).save)(doc, dest.as_ptr(), format.as_ptr(), std::ptr::null());
        ((*document).destroy)(doc);
        ((*api).destroy)(office);
        (ok != 0).then_some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use writer_paths::ABSENT;

    #[test]
    fn missing_engine_fails_without_searching_path() {
        let temp = tempfile::tempdir().unwrap();
        assert_eq!(library(temp.path()).unwrap_err().to_string(), ABSENT);
        let name =
            std::env::consts::DLL_PREFIX.to_owned() + "mergedlo" + std::env::consts::DLL_SUFFIX;
        let path = temp.path().join(name);
        let stub =
            std::env::consts::DLL_PREFIX.to_owned() + "sofficeapp" + std::env::consts::DLL_SUFFIX;
        std::fs::write(temp.path().join(stub), b"stub").unwrap();
        std::fs::write(&path, []).unwrap();
        assert_eq!(library(temp.path()).unwrap(), path);
    }

    #[test]
    fn incomplete_tables_are_rejected() {
        let size = size_of::<usize>();
        let mut handle = Handle::<DocumentApi> {
            class: (&size as *const usize).cast(),
        };
        assert!(unsafe { checked(&mut handle) }.is_none());
        assert!(unsafe { checked::<Office>(std::ptr::null_mut()) }.is_none());
    }
}
