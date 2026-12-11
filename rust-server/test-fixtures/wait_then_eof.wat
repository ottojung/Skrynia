(module
  (import "skrynia_v3_2" "read1" (func $r (param i32) (result i32)))
  (import "skrynia_v3_2" "write1" (func $w (param i32 i32) (result i32)))
  (memory (export "memory") 1)
  (data (i32.const 0) "A")
  (func (export "skrynia_main") (param $in i32) (param $out i32) (result i32)
    (local $b i32)
    (drop (call $r (local.get $in)))
    (drop (call $w (local.get $out) (i32.load8_u (i32.const 0))))
    (loop $eof
      (local.set $b (call $r (local.get $in)))
      (br_if $eof (i32.ge_s (local.get $b) (i32.const 0))))
    (i32.const 0)))
