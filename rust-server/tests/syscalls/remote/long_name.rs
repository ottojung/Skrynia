#[test]
fn long_ffi_name_and_header_roundtrip_as_declared() {
    use super::{ROOT, kernel, provider};
    let name = format!("f-{}", "x".repeat(70_000));
    let root = ROOT.replace("\"double\"", &format!("\"{name}\""));
    let body =
        format!(r#"{{"functions":[{{"name":"{name}","params":["i32"],"results":["i32"]}}]}}"#);
    let discovery = provider::Discovery {
        status: 200,
        body,
        reply: provider::wire(&[(0x32, 255)]),
        request: Some(provider::wire(&[(0x32, u32::MAX as u64)])),
        expected_path: Some(format!("/{name}")),
        response_headers: vec![format!("x-{}: v", "h".repeat(70_000))],
        ..Default::default()
    };
    let provider = provider::start(discovery, 3);
    let calls = libskrynia::Syscalls::http(&provider.url).unwrap();
    let kernel = kernel(&root, calls).unwrap();
    assert_eq!(kernel.invoke(b"").unwrap(), vec![255, 0, 0, 0]);
    provider.join();
}
