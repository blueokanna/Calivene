#[path = "../../../../frb_codegen/src/library/utils/project_yaml.rs"]
mod project_yaml;

use nextjson::Value;
use nextjson::formats::{Toml, decode_with};
use std::cell::RefCell;

// A synchronous Wasm instance is private to one Dart isolate. The host writes
// input into the allocated slice and copies the result before the next call.
thread_local! {
    static BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn prepare(len: usize) -> *mut u8 {
    BUFFER.with_borrow_mut(|buffer| {
        buffer.resize(len, 0);
        buffer.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn decode(toml: bool) -> i32 {
    BUFFER.with_borrow_mut(|buffer| {
        let parsed: nextjson::Result<Value> = if toml {
            decode_with(buffer, Toml)
        } else {
            project_yaml::decode_project_yaml(buffer)
        };
        match parsed.and_then(|value| nextjson::to_vec(&value)) {
            Ok(json) => {
                *buffer = json;
                buffer.len() as i32
            }
            Err(error) => {
                *buffer = error.to_string().into_bytes();
                -(buffer.len() as i32)
            }
        }
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn result_ptr() -> *const u8 {
    BUFFER.with_borrow(|buffer| buffer.as_ptr())
}
