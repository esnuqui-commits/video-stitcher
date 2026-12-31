"""Adapt the ONNX Runtime bindings to 1.22, the newest prebuilt x86-64 macOS runtime (CI only)."""


def edit(path, change):
    with open(path, encoding="utf-8") as stream:
        old = stream.read()
    new = change(old)
    assert new != old, path
    with open(path, "w", encoding="utf-8") as stream:
        stream.write(new)


def session(s):
    s = s.replace("GraphOptimizationLevel::Level3", "GraphOptimizationLevel::All")
    a = s.index("        // Optional runtime-loaded plugin EPs")
    b = s.index("        let mut dml_registered")
    s = s[:a] + s[b:]
    a = s.index("fn assigned_execution_providers(")
    b = s.index("fn canonical_ep_sort_key(")
    return (s[:a] + "fn assigned_execution_providers(_session: &Session) -> Result<Vec<(String, usize)>, ort::Error> {\n"
            "    Ok(Vec::new())\n}\n\n" + s[b:])


edit("crates/reco-detect/Cargo.toml", lambda s: s.replace('"api-24"', '"api-21"'))
edit("crates/reco-detect/src/ort_session.rs", session)
print("Intel patch applied")
