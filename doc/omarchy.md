# Omarchy desktop build

The Linux desktop app follows Omarchy's active palette. Its surfaces and
terminal start in the current theme and update about two seconds after a theme
change, without restarting the app or its SSH sessions. When Omarchy is not
installed, the normal Light and Dark controls still work.

Build the desktop binary from the repository root:

```sh
(cd crates/omnyssh-gui/ui && npm ci && npm run build)
cargo build --locked --release -p omnyssh-gui --features tauri/custom-protocol
```

The binary is `target/release/OmnySSH`. It uses system GTK 3, WebKitGTK 4.1,
and their usual Tauri build and runtime dependencies. This is a native build,
not an AppImage; do not pass AppImage-specific options to it.

The desktop identifier and config locations are unchanged. Keep the original
AppImage as a rollback and close OmnySSH normally before opening the new build
through the existing launcher. Rebuild from this branch to retain Omarchy
support when updating; replacing it with a stock AppImage removes it.
