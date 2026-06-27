use crate::{crdt, storage, search, LoomConfig};
use libc::c_char;
use std::ffi::{CStr, CString};
use std::path::Path;
use std::sync::Mutex;

static ENGINE: once_cell::sync::Lazy<Mutex<Option<EngineState>>> =
    once_cell::sync::Lazy::new(|| Mutex::new(None));

#[allow(dead_code)]
struct EngineState {
    storage: storage::Storage,
    sync_state: crdt::SyncState,
}

fn config_from_path(path: *const c_char) -> Option<LoomConfig> {
    if path.is_null() {
        return Some(LoomConfig::default());
    }
    let c_str = unsafe { CStr::from_ptr(path) };
    let path_str = c_str.to_str().ok()?;
    Some(LoomConfig {
        data_dir: Path::new(path_str).to_path_buf(),
        ..Default::default()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn loom_init(path: *const c_char) -> i32 {
    let config = match config_from_path(path) {
        Some(c) => c,
        None => return -1,
    };

    match crate::init(config) {
        Ok(()) => 0,
        Err(e) => {
            log::error!("Init failed: {e}");
            -1
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn loom_open(path: *const c_char) -> i32 {
    let config = match config_from_path(path) {
        Some(c) => c,
        None => return -1,
    };

    match storage::Storage::open(&config.data_dir) {
        Ok(storage) => {
            let state = EngineState {
                storage,
                sync_state: crdt::SyncState::new("local"),
            };
            let mut engine = ENGINE.lock().unwrap();
            *engine = Some(state);
            0
        }
        Err(e) => {
            log::error!("Open failed: {e}");
            -1
        }
    }
}

fn with_engine<F, T>(f: F) -> Result<T, String>
where
    F: FnOnce(&mut EngineState) -> Result<T, String>,
{
    let mut engine = ENGINE.lock().map_err(|e| e.to_string())?;
    match engine.as_mut() {
        Some(state) => f(state),
        None => Err("Engine not initialized".to_string()),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn loom_create_page(
    title: *const c_char,
    page_type: *const c_char,
    parent_id: *const c_char,
) -> *mut c_char {
    let title = unsafe { CStr::from_ptr(title) }.to_str().unwrap_or("Untitled");
    let ptype = unsafe { CStr::from_ptr(page_type) }.to_str().unwrap_or("document");
    let parent = if parent_id.is_null() {
        None
    } else {
        unsafe { CStr::from_ptr(parent_id) }.to_str().ok()
    };

    let page_type = match ptype {
        "database" => storage::PageType::Database,
        "canvas" => storage::PageType::Canvas,
        _ => storage::PageType::Document,
    };

    let result = with_engine(|engine| {
        engine
            .storage
            .create_page(title, &page_type, parent)
            .map_err(|e| e.to_string())
    });

    match result {
        Ok(page) => {
            let json = serde_json::to_string(&page).unwrap_or_default();
            CString::new(json).unwrap_or_default().into_raw()
        }
        Err(e) => {
            let err = format!("{{\"error\":\"{e}\"}}");
            CString::new(err).unwrap_or_default().into_raw()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn loom_get_page(id: *const c_char) -> *mut c_char {
    let id = unsafe { CStr::from_ptr(id) }.to_str().unwrap_or("");

    let result = with_engine(|engine| {
        engine
            .storage
            .get_page(id)
            .map_err(|e| e.to_string())
    });

    match result {
        Ok(Some(page)) => {
            let json = serde_json::to_string(&page).unwrap_or_default();
            CString::new(json).unwrap_or_default().into_raw()
        }
        Ok(None) => CString::new("null").unwrap_or_default().into_raw(),
        Err(e) => {
            let err = format!("{{\"error\":\"{e}\"}}");
            CString::new(err).unwrap_or_default().into_raw()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn loom_update_page_content(id: *const c_char, content: *const c_char) -> i32 {
    let id = match unsafe { CStr::from_ptr(id) }.to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };
    let content = match unsafe { CStr::from_ptr(content) }.to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };

    match with_engine(|engine| {
        engine
            .storage
            .update_page_content(id, content)
            .map_err(|e| e.to_string())
    }) {
        Ok(()) => 0,
        Err(_) => -1,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn loom_search(query: *const c_char, path: *const c_char) -> *mut c_char {
    let query_str = unsafe { CStr::from_ptr(query) }.to_str().unwrap_or("");
    let search_path = if path.is_null() {
        None
    } else {
        unsafe { CStr::from_ptr(path) }.to_str().ok()
    };

    let search_query = search::SearchQuery {
        pattern: query_str.to_string(),
        ..Default::default()
    };

    let root = search_path.map(Path::new).unwrap_or(Path::new("."));
    let results = search::SearchEngine::search(root, &search_query);

    match results {
        Ok(results) => {
            let json = serde_json::to_string(&results).unwrap_or_else(|_| "[]".to_string());
            CString::new(json).unwrap_or_default().into_raw()
        }
        Err(e) => {
            let err = format!("{{\"error\":\"{e}\"}}");
            CString::new(err).unwrap_or_default().into_raw()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn loom_free_string(s: *mut c_char) {
    if !s.is_null() {
        unsafe {
            let _ = CString::from_raw(s);
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn loom_close() {
    let mut engine = ENGINE.lock().unwrap();
    *engine = None;
}
