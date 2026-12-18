use std::cell::RefCell;
// One instance per request. Keep the buffer alive across the JS/Wasm boundary.
thread_local! {
    static BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
pub extern "C" fn allocate(len: usize) -> *mut u8 {
    BUFFER.with_borrow_mut(|bytes| {
        bytes.resize(len, 0);
        bytes.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn run() -> u32 {
    let [method, path, query, body]: [String; 4] =
        BUFFER.with_borrow(|bytes| serde_json::from_slice(bytes).unwrap());
    let (status, response) = respond(&method, &path, &query, &body);
    BUFFER.set(response.into_bytes());
    status.into()
}

#[unsafe(no_mangle)]
pub extern "C" fn output() -> *const u8 {
    BUFFER.with_borrow(|bytes| bytes.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn length() -> usize {
    BUFFER.with_borrow(Vec::len)
}
