# Vortex Player

Windows-first Rust desktop media player. UI: GPUI.

## Build
Pushes to `main` and manual workflow dispatch trigger a Windows x64 release build.
The executable is uploaded as the `VortexPlayer-windows-x64` GitHub Actions artifact.

## Current scope
This is the initial GPUI application shell. Playback engine integration (libmpv),
video presentation, subtitles, audio-track controls, and media-library features
are not implemented yet. Do not treat this build as a KMPlayer replacement.
