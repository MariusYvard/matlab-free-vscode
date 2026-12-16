use mfv_core::{handle, Session};

fn frame(sources: &[&str]) -> Vec<u8> {
    let mut bytes = vec![];
    for source in sources {
        bytes.extend((source.len() as u32).to_le_bytes());
        bytes.extend(source.as_bytes());
    }
    bytes
}

#[test]
fn malformed_sequences_never_commit() {
    let mut s = Session::default();
    s.run("a=7;").unwrap();
    for bad in [
        vec![0],
        vec![255; 4],
        vec![1, 0, 0, 0, 255],
        frame(&["a=3;"; 32]),
        frame(&["unknown_var;"]),
    ] {
        let mut bytes = frame(&["a=2;"]);
        bytes.extend(bad);
        assert!(handle(&mut s, 26, &bytes).is_err());
        assert_eq!(s.run("disp(a)").unwrap()["text"], "7\n");
    }
    let data = handle(&mut s, 26, &frame(&["a=12; % é", "disp(a+1)"])).unwrap();
    let out: serde_json::Value = serde_json::from_slice(&data).unwrap();
    assert_eq!(out["steps"][1]["text"], "13\n");
    assert!(out["steps"][0].get("vars").is_none());
    assert_eq!(out["vars"][0]["name"], "a");
}

#[test]
fn cache_survives_aliases_without_reusing_stale_results() {
    let mut s = Session::default();
    for (setup, expr, change, expected) in [
        ("A=eye(16); B=eye(16);", "A*B", "B(16,16)=3;", "3"),
        ("A=eye(16);", "A^2", "A(16,16)=4;", "16"),
        ("A=eye(16); b=ones(16,1);", "A\\b", "b(16)=9;", "9"),
        ("x=ones(1,256);", "fft(x)", "x(1)=2;", "1"),
    ] {
        s.run(setup).unwrap();
        s.run(&format!("y={expr}; y(end)=99; z={expr};")).unwrap();
        assert_ne!(s.run("disp(z(end))").unwrap()["text"], "99\n");
        let out = s
            .run(&format!("{change} y={expr}; disp(real(y(end)))"))
            .unwrap();
        assert_eq!(out["text"], format!("{expected}\n"));
    }
}
