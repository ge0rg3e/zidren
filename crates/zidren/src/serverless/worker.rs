use std::{
    cell::RefCell,
    future::{Future, poll_fn},
    pin::Pin,
    task::{Poll, Waker},
};

type Handler = Pin<Box<dyn Future<Output = (u16, String, Option<String>)>>>;
// One instance per request. Keep the buffer alive across the JS/Wasm boundary.
thread_local! {
    static HANDLER: RefCell<Option<Handler>> = const { RefCell::new(None) };
    static SQL: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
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
    let [method, path, query, body, cookies, protocol]: [String; 6] =
        BUFFER.with_borrow(|bytes| serde_json::from_slice(bytes).unwrap());
    HANDLER.set(Some(Box::pin(async move {
        respond(&method, &path, &query, &body, &cookies, protocol == "https:").await
    })));
    resume()
}

// Status zero asks the host to execute one query and resume with its JSON rows.
#[unsafe(no_mangle)]
pub extern "C" fn resume() -> u32 {
    let mut handler = HANDLER.take().unwrap();
    let mut cx = std::task::Context::from_waker(Waker::noop());
    match handler.as_mut().poll(&mut cx) {
        Poll::Ready((status, response, cookie)) => {
            if let Some(value) = cookie {
                #[link(wasm_import_module = "zidren")]
                unsafe extern "C" { fn set_cookie(ptr: *const u8, len: usize); }
                // The Worker copies the header before this string is dropped.
                unsafe { set_cookie(value.as_ptr(), value.len()) };
            }
            BUFFER.set(response.into_bytes());
            status.into()
        }
        Poll::Pending => {
            BUFFER.set(SQL.take().expect("expected a Neon query"));
            HANDLER.set(Some(handler));
            0
        }
    }
}

impl Context {
    /// Bind text values to PostgreSQL placeholders and return the rows as JSON.
    pub async fn sql(&self, query: &'static str, params: &[&str]) -> Result<Vec<Data>> {
        let mut request = Some(
            json!({ "query": query, "params": params })
                .to_string()
                .into_bytes(),
        );
        poll_fn(move |_| {
            if let Some(bytes) = request.take() {
                assert!(
                    SQL.replace(Some(bytes)).is_none(),
                    "await one query at a time"
                );
                return Poll::Pending;
            }
            Poll::Ready(BUFFER.with_borrow(|bytes| {
                serde_json::from_slice(bytes)
                    .map_err(|_| Error::Internal("Neon query failed".into()))
            }))
        })
        .await
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn output() -> *const u8 {
    BUFFER.with_borrow(|bytes| bytes.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn length() -> usize {
    BUFFER.with_borrow(Vec::len)
}
