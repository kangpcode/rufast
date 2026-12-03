# rufast-desktop

Desktop backend for the [Rufast](https://github.com/kangpcode/rufast) framework (Tauri v2).

- `IpcBridge`: invoke core actions in-process (no HTTP) and get serializable `IpcError` values across the Tauri IPC boundary.
- `vibrancy`: Mica/Acrylic/vibrancy helpers (real `window-vibrancy` wiring lands with the Tauri toolchain).

```rust
let bridge = IpcBridge::new(ctx);
let out = bridge.invoke_ipc("health.ping", serde_json::json!({"message":"hi"})).await?;
```

License: MIT OR Apache-2.0.