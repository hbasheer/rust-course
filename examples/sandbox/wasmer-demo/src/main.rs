use wasmer::{Instance, Module, Store, Value, imports};

const WAT: &str = r#"
(module
  (func $add (export "add") (param i32 i32) (result i32)
    local.get 0
    local.get 1
    i32.add)
  (func $fib (export "fib") (param $n i32) (result i32)
    (if (result i32) (i32.lt_s (local.get $n) (i32.const 2))
      (then (local.get $n))
      (else (i32.add
        (call $fib (i32.sub (local.get $n) (i32.const 1)))
        (call $fib (i32.sub (local.get $n) (i32.const 2))))))))
"#; // WebAssembly text format; a .wasm file from any language works the same

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut store = Store::default();
    let module = Module::new(&store, WAT)?; // compile the module
    let instance = Instance::new(&mut store, &module, &imports! {})?; // no imports needed

    let add = instance.exports.get_function("add")?;
    let result = add.call(&mut store, &[Value::I32(2), Value::I32(40)])?;
    println!("add(2, 40) = {:?}", result[0]);

    let fib = instance.exports.get_typed_function::<i32, i32>(&store, "fib")?; // typed: checked once
    println!("fib(20) = {}", fib.call(&mut store, 20)?);
    Ok(())
}
