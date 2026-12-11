(module
  ;; An evaluated program: same fixed kernel imports, same entrypoint,
  ;; and its own private linear memory as the root.
  (import "skrynia_v3_2" "write1" (func $write (param i32 i32) (result i32)))
  (func (export "skrynia_main")
    (param $input_fd i32) (param $output_fd i32) (result i32)
    (drop (call $write (local.get $output_fd) (i32.const 90)))
    (i32.const 0))
)
