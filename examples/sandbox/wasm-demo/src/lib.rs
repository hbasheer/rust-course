use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    // functions provided by JavaScript
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
    fn alert(s: &str);
}

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    // callable from JavaScript as greet("Ana")
    log(&format!("greet called with {name}"));
    format!("Hello, {name}!")
}

#[wasm_bindgen]
pub struct Counter {
    count: u32,
}

#[wasm_bindgen]
impl Counter {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Counter {
        Counter { count: 0 }
    }

    pub fn increment(&mut self) -> u32 {
        self.count += 1;
        if self.count == 10 {
            alert("ten clicks!");
        }
        self.count
    }
}

impl Default for Counter {
    fn default() -> Self {
        Self::new()
    }
}
