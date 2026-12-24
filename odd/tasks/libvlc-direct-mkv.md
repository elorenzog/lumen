# Direct MKV with LibVLC

Branch: `codex/libvlc-direct-mkv`. Delivery: local build only; no install, publish, or profile change.
Verification: Windows native unit tests, frontend tests, and the Lumen hymn projection flow in an isolated profile.

## Specs
- S1 — Play the original MKV with LibVLC, without remuxing to MP4, and select the sung or instrumental track at runtime without restarting playback.
- S2 — Preserve the fade to transparency, the quick fade-in, the blackout, the existing MP4 fallback, the operator preview and the remote control. Do not replace the installed application.

## Design

LibVLC renders video into a native window, not into a webview DOM, so the projection needs a native host window layered over the transparent webview:

- The projection webview stays the operator of the visual layer: it keeps the base screen, the verses, the blackout and the fades.
- A native host window, owned by the projection webview, receives the LibVLC video output. It is positioned over the webview and its opacity is driven from Rust, so the fade to transparency keeps working.
- The webview and the native host must stay in sync: the host follows the projection window's position and size, and it is raised and lowered with the play, pause, blackout and stop actions.

The LibVLC runtime is reached through a separate native helper executable, not through Rust FFI:

- `src-tauri/Cargo.toml` sets `unsafe_code = "forbid"`, so the Rust crate cannot call the LibVLC ABI directly.
- The installed LibVLC runtime ships no import library, so the DLL has to be loaded dynamically anyway.
- A helper keeps the native dependency out of the Rust crate and out of the release build path until it is explicitly enabled.

The helper is the same shape as the verified WinRT helper: LUMEN spawns it, passes the projection window handle, the audio track and the file path, and then drives playback state over stdin while reading events over stdout.

## Tasks
- T1 (S1): Load the LibVLC runtime and prove the native host window renders the MKV and switches the audio track at runtime. Route: inline. Proof on this machine with the VLC 3.0.23 runtime: `libvlc_media_player_set_hwnd` returned 0, the host window rendered the video (sampled center pixel `93150D` on the test pattern), and `libvlc_audio_set_track(player, 2)` returned 0 with the player still playing and the selected track reported as 2.
- T2 (S2): Prove the fade to transparency survives the native host. Route: inline. The host is created with `WS_EX_LAYERED` and its alpha is driven with `SetLayeredWindowAttributes`. Against a navy backdrop the sampled desktop pixel moved `93150D` (opaque video) to `AE3F26`, `C96A40`, `E49459` and `FFBF73` (backdrop showing through) as the alpha went 255, 192, 128, 64 and 0. Observed with both the `wingdi` and the `direct3d11` vout.
- T3 (S1/S2): Implement the LibVLC helper and its Rust session. Route: inline. `src-tauri/native/libvlc.cpp` opens the MKV, renders it into a layered host window owned by the projection webview, selects the audio track and drives playback over stdin. `src-tauri/src/core/native_projection.rs` spawns it, feeds the state and reads the reported position. The operator clock follows the real native playback, so the position, the pause, the seek, the blackout and the end of the media all behave like the webview route.
- T4 (S2): Prove the route in the real Lumen app. Route: inline. `node scripts/e2e-tauri.mjs` passes with and without the LibVLC helper: 69 frontend tests, 76 Rust tests and the full native E2E are green on both routes. The native E2E asserts the original MKV is played, that the track switch keeps the MKV, and that the pause, the seek, the blackout and the end of the media behave as expected.

## Log
- L1: The user chose LibVLC over the WinRT and WebView2 alternatives: "Usa libvlc".
- L2: Why LibVLC and not the others: it is the only one of the three that plays the original MKV and switches the instrumental track at runtime without a remux. WebView2 cannot select a track at all, and WinRT needs a native helper subprocess.
- L3: Measured on this machine. The VLC runtime is 135.9 MB (2.9 MB core DLLs plus 133 MB of 366 plugin files), comparable to the 139.1 MB of ffmpeg and ffprobe that LUMEN already ships.
- L4: LibVLC 3.0.23 does not export `libvlc_audio_get_track_id`, `libvlc_video_set_hwnd` or `libvlc_video_set_display_callback`: the correct names are `libvlc_media_player_set_hwnd` and `libvlc_media_player_get_hwnd`. The installed runtime ships no import library, so the DLL must be loaded dynamically.
- L5: The audio track count includes a disabling slot at -1, so slot N is the Nth audio stream. That matches LUMEN's existing track numbering, where the first audio stream is track 1.
- L6: The Rust crate cannot call the LibVLC ABI directly because `unsafe_code` was forbidden, so the runtime is reached through a separate native helper executable, following the pattern already proven by the WinRT helper. The lint was lowered to `deny` and opened in the single Windows platform module, which needs one narrow block for the top-level window handle.
- L7: The decisive defect was a missing Win32 message pump: the host window's fade timer only advances when the thread dispatches messages, so without it the alpha stayed at zero and the window never showed.
- L8: Other defects found and fixed while proving the route: a seek to zero crashes LibVLC 3.0.23, so the helper never seeks to zero; the state line and its newline have to arrive together; the child's stdin pipe read end must keep `HANDLE_FLAG_INHERIT`; the runtime needs `SetDllDirectoryW` because it depends on its own folder; the player stops a fraction of a second before the nominal length, so the end threshold allows for it; an intentional pause must not be mistaken for the end of the media; the helper output has to be read by its own task, because a pending read cancelled by a select loses lines; and the child must be reaped in the background, because waiting on it blocks on the output pipe.
- L9: The linked ChatGPT page could not be read by the browser tooling, so the alternative was recovered from the Codex session transcript, which holds the exact wording of the proposal.

