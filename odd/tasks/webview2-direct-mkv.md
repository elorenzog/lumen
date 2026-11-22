# Direct MKV through WebView2 without remux

Branch: `codex/webview2-direct-mkv`. Delivery: local build only; no install, publish, or profile change.
Verification: Windows native unit tests, frontend tests, and the Lumen hymn projection flow in an isolated profile.

## Specs
- S1 — "reproducir el MKV directamente cuando elegis la primera pista" and "preparar un MP4 solo si elegis otra pista o el MKV no se puede reproducir directamente": play the original MKV in the existing WebView2 projection when the selected track is the first audio stream and the codecs are WebView2-compatible, and keep the MP4 remux as the fallback for every other case.
- S2 — Preserve the existing selection of the sung or instrumental track, the fade to transparency, the quick fade-in, the blackout and the MP4 fallback. Do not replace the installed application.

## Tasks
- T1 (S1): Serve `.mkv` with the `video/x-matroska` media type from the local media server. Route: inline. The server already answers `Range` requests and sends `Accept-Ranges: bytes`; only the media type defaulted to `video/mp4`. Verified by `matroska_files_are_served_with_the_matroska_media_type`.
- T2 (S1): Choose the original MKV when the selected track is the first audio stream and the video is H.264 and the audio is AAC or MP3; otherwise keep the current remux. Route: inline. The decision happens before the cache lookup so the route does not depend on what a previous run happened to prepare. Verified by `direct_playback_needs_the_first_audio_stream_and_decodable_codecs`, `first_audio_track_plays_the_original_file_without_remuxing` and `a_later_audio_track_still_uses_the_prepared_mp4`.
- T3 (S2): Prove the route end to end in the real Lumen app with the existing native E2E harness, including the selected first track playing the MKV and the second track falling back to MP4. Route: inline. `node scripts/e2e-tauri.mjs` passes. The first track is served as `video/x-matroska` with `accept-ranges: bytes` and decodes in the projection webview with `readyState` 4, 640x360, decoded audio bytes and no error; the second track is served as `video/mp4`. 69 frontend tests and 75 Rust tests pass.

## Log
- L1: The user pointed to the alternative proposed in the ChatGPT conversation: "La mejora sería reproducir el MKV directamente cuando elegís la primera pista y preparar un MP4 solo si elegís otra pista o el MKV no se puede reproducir directamente. Así evitamos la espera cuando no hace falta, sin perder la selección de audio. Todavía no cambié la app."
- L2: Source of that proposal, read from the Codex transcript of the original session: the WebView2 test proved a real unmodified MKV played with decoded video and audio, and that the runtime always chose the first audio stream even when the second was flagged as default, with no `audioTracks` selector exposed.
- L3: Known limit from that same test: WebView2 has no `HTMLMediaElement.audioTracks`, so the direct route can only serve the first audio stream. The remux stays for the instrumental track.
- L4: The linked ChatGPT page could not be read through the browser tooling, so the alternative was recovered from the Codex session transcript at `.codex/sessions/2026/11/18/rollout-2026-11-18T09-27-06-01a1eed6-*.jsonl`, which holds the exact wording of the proposal.
- L5: Observed live in the running build: the first track plays the MKV directly with `readyState` 4 at 1280x720, `webkitAudioDecodedByteCount` above zero and no error, served as `video/x-matroska`, with no WinRT helper process involved. The whole route adds one media type and one decision; no new dependency, no native helper, no installer change.

