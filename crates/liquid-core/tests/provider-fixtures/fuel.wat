(module
  (memory (export "memory") 5)
  (func (export "input") (param i32) (result i32) i32.const 0)
  (func (export "resolve") (param i32 i32) (result i64)
    (loop $forever (br $forever)) unreachable))
