//! Runs an app's module: WebAssembly with **nothing** from this computer.
//! The module imports no function, so it can't open a file, reach the network, read the keychain or see the clock. It is
//! a function from JSON to JSON. What it wants done it asks for in its answer, and the host decides:
//!
//! in:  { "tool", "args", "now" (unix seconds), "offsetMinutes" (local time), "state", "response": { "status", "body" } }
//! out: { "fetch": { "url", "method", "body" }, "state" } — KOY makes the request and calls again with the response;
//!      { "result": "text" } or { "error": "text" } — done.
//!
//! Every call is a fresh instance with a limit on its steps and its memory, so it keeps nothing and can't hang KOY.
//! The module exports `memory`, `koy_alloc(len) -> ptr` and `koy_call(ptr, len) -> ptr << 32 | len`.

use wasmi::{Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder};

/// how much a module may compute in one call
const FUEL: u64 = 2_000_000_000;
const MAX_MEMORY: usize = 64 * 1024 * 1024;
/// the largest JSON in or out
const MAX_JSON: usize = 4 * 1024 * 1024;

fn load(bytes: &[u8]) -> Result<(Engine, Module), String> {
    let mut c = Config::default();
    c.consume_fuel(true);
    let engine = Engine::new(&c);
    let m = Module::new(&engine, bytes).map_err(|_| "the app's module isn't one KOY can run".to_string())?;
    if m.imports().next().is_some() {
        return Err("the app's module asks for access to this computer, so KOY doesn't run it".into());
    }
    Ok((engine, m))
}

/// Can KOY run it? (When it is downloaded, before anything is installed.)
pub fn check(bytes: &[u8]) -> Result<(), String> {
    load(bytes).map(|_| ())
}

/// One call. Blocking: run it off the async threads.
pub fn call(bytes: &[u8], input: &str) -> Result<String, String> {
    let broke = |_| "the app's module stopped working on this".to_string();
    if input.len() > MAX_JSON {
        return Err("that is too much for the app's module".into());
    }
    let (engine, m) = load(bytes)?;
    let limits: StoreLimits = StoreLimitsBuilder::new().memory_size(MAX_MEMORY).instances(1).tables(4).memories(1).build();
    let mut store = Store::new(&engine, limits);
    store.limiter(|l| l);
    store.set_fuel(FUEL).map_err(broke)?;
    let inst = Linker::<StoreLimits>::new(&engine).instantiate_and_start(&mut store, &m).map_err(broke)?;
    let bad = || "the app's module isn't complete".to_string();
    let memory = inst.get_memory(&store, "memory").ok_or_else(bad)?;
    let alloc = inst.get_typed_func::<i32, i32>(&store, "koy_alloc").map_err(|_| bad())?;
    let run = inst.get_typed_func::<(i32, i32), i64>(&store, "koy_call").map_err(|_| bad())?;
    let at = alloc.call(&mut store, input.len() as i32).map_err(broke)?;
    memory.write(&mut store, at as u32 as usize, input.as_bytes()).map_err(|_| bad())?;
    let out = run.call(&mut store, (at, input.len() as i32)).map_err(broke)? as u64;
    let (ptr, len) = ((out >> 32) as usize, (out & 0xffff_ffff) as usize);
    if len > MAX_JSON {
        return Err("the app's module answered too much".into());
    }
    // a length past the module's memory is refused here, not read
    let data = memory.data(&store).get(ptr..ptr.saturating_add(len)).ok_or_else(bad)?;
    String::from_utf8(data.to_vec()).map_err(|_| bad())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wat(body: &str) -> Vec<u8> {
        wat::parse_str(format!("(module {body})")).unwrap()
    }
    const ECHO: &str = r#"(memory (export "memory") 1) (func (export "koy_alloc") (param i32) (result i32) i32.const 1024)
        (func (export "koy_call") (param i32 i32) (result i64) local.get 0 i64.extend_i32_u i64.const 32 i64.shl local.get 1 i64.extend_i32_u i64.or)"#;

    #[test]
    fn a_module_turns_text_into_text_and_nothing_else() {
        assert_eq!(call(&wat(ECHO), "{\"a\":\"Xin chào\"}").unwrap(), "{\"a\":\"Xin chào\"}");
    }

    #[test]
    fn a_module_that_wants_anything_from_the_computer_is_refused() {
        for import in [r#"(import "wasi_snapshot_preview1" "fd_write" (func (param i32 i32 i32 i32) (result i32)))"#, r#"(import "env" "x" (func))"#, r#"(import "env" "memory" (memory 1))"#] {
            assert!(check(&wat(import)).unwrap_err().contains("access to this computer"), "{import}");
        }
        assert!(check(b"not wasm").is_err() && check(&[]).is_err());
    }

    #[test]
    fn a_module_cant_hang_fill_memory_or_point_outside_its_own() {
        let with = |f: &str| wat(&format!(r#"(memory (export "memory") 1) (func (export "koy_alloc") (param i32) (result i32) i32.const 0) (func (export "koy_call") (param i32 i32) (result i64) {f})"#));
        assert!(call(&with("(loop br 0) i64.const 0"), "{}").is_err(), "endless");
        // growing past the limit fails (-1): the module goes on without the memory
        let grown = call(&with("i32.const 2000 memory.grow i32.const -1 i32.eq (if (then) (else unreachable)) i64.const 0"), "{}");
        assert_eq!(grown.unwrap(), "");
        assert!(call(&with("i64.const 0x0000ffff00010000"), "{}").is_err(), "past its memory");
        assert!(call(&with("i64.const 0x00000000ffffffff"), "{}").is_err(), "too long");
        assert!(call(&with("unreachable"), "{}").is_err());
    }
}
