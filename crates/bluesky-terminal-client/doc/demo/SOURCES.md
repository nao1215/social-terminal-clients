# Demo media sources

The README fixture reuses the photos and illustrations already checked into this directory. No media is fetched while recording.

| Demo file | Source | Conversion |
|---|---|---|
| `watercolours0.ts` | `owl.jpg` and `reading.jpg` in this directory | Six-second tour, three seconds per illustration, centered 640 × 360 crop with a slow zoom, 12 fps, H.264 baseline, YUV420p, CRF 28, no audio, packaged as MPEG-TS |
| `watercolours.m3u8` | `watercolours0.ts` in this directory | Local HLS media playlist for the six-second video |

`doc/img/demo.gif`, `viewer.gif`, `thread.png` and `compose.png` are recordings of the fictional local fixture, produced by `DISPLAY=:99 doc/record-demo.sh readme` at 1120 × 700 pixels, UTC, English, with the bluesky theme. Both GIFs use 6 fps and the shared 96-color diff palette without dithering in `scripts/record-readme.sh` at the workspace root. Timeline autoplay is disabled so the GIFs end on still frames; the viewer plays video. The last captured GIF frame is held for 1.5 seconds.
