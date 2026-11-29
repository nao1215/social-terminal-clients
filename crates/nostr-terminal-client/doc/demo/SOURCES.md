# Demo media sources

The author's files in `nao1215/debimate` are the only media sources. The paths below are relative to that repository; avatar crops use the local `scene.jpg` frame.

| Demo file | Original path | Conversion |
|---|---|---|
| `scene.mp4` | `content/weeknotes/2026/10-26/succubus-demo.gif` | First 10 seconds, 640 pixels wide, 12 fps, H.264 baseline, YUV420p, CRF 28, no audio |
| `scene.jpg` | `content/weeknotes/2026/10-26/succubus-demo.gif` | JPEG frame at 2 seconds from the converted video |
| `avatar-0.jpg` | `scene.jpg` in this directory, from the animation above | Square crop at (155, 30), 140 pixels wide, resized to 128 × 128 pixels |
| `avatar-1.jpg` | `scene.jpg` in this directory, from the animation above | Square crop at (40, 80), 96 pixels wide, resized to 128 × 128 pixels |
| `avatar-2.jpg` | `scene.jpg` in this directory, from the animation above | Square crop at (280, 85), 100 pixels wide, resized to 128 × 128 pixels |
| `avatar-3.jpg` | `scene.jpg` in this directory, from the animation above | Square crop at (100, 170), 96 pixels wide, resized to 128 × 128 pixels |
| `lobby.jpg` | `content/weeknotes/2026/10-26/succubus-lobby.webp` | 640 pixels wide, JPEG quality 4 |
| `collab.jpg` | `content/weeknotes/2026/10-26/succubus-collab.webp` | 640 pixels wide, JPEG quality 4 |

`doc/demo/demo.gif`, `viewer.gif`, `thread.png` and `compose.png` are recordings of the fictional local fixture, produced by `DISPLAY=:99 doc/record-demo.sh readme` at 1120 × 700 pixels, UTC, English, with the gruvbox theme. Both GIFs use 6 fps and the shared 96-color diff palette without dithering in `scripts/record-readme.sh` at the workspace root. Timeline autoplay is disabled so the GIFs end on still frames; the viewer plays video. The last captured GIF frame is held for 1.5 seconds.
