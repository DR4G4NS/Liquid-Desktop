;; The partner API prefixes a JSON descriptor with a 7-byte anti-XSSI header.
;; This adapter accepts only that prefix and returns a slice of its input.
(module
  (memory (export "memory") 5 16)
  (func (export "input") (param i32) (result i32) i32.const 1024)
  (func (export "resolve") (param $p i32) (param $n i32) (result i64)
    local.get $n i32.const 7 i32.le_u if unreachable end
    local.get $p i32.load i32.const 0x5545514c i32.ne if unreachable end ;; LQEU
    local.get $p i32.load16_u offset=4 i32.const 0x3a31 i32.ne if unreachable end ;; 1:
    local.get $p i32.load8_u offset=6 i32.const 10 i32.ne if unreachable end
    local.get $p i32.const 7 i32.add i64.extend_i32_u i64.const 32 i64.shl
    local.get $n i32.const 7 i32.sub i64.extend_i32_u i64.or))
