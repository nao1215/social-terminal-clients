# Demo media sources

The author's files in `nao1215/debimate` are the only media sources. All paths below are relative to that repository.

| Demo file | Original path | Conversion |
|---|---|---|
| `protocol.mp4` | `content/post/ja/2026-06-07-クレカ決済で用いる通信規格ISO 8583の概要とiso8583tool・tornagoの紹介/images/iso8583tool-demo-view.gif` | Full clip (4.42 seconds), 640 pixels wide, 12 fps, H.264 baseline, YUV420p, CRF 28, no audio |
| `protocol.jpg` | `content/post/ja/2026-06-07-クレカ決済で用いる通信規格ISO 8583の概要とiso8583tool・tornagoの紹介/images/iso8583tool-demo-view.gif` | JPEG frame at 2 seconds from the converted video |
| `protocol-detail.jpg` | `protocol.mp4` in this directory | JPEG frame at 3.5 seconds, cropped to the 640 × 300 field detail at (0, 115) |

`doc/demo/demo.gif`, `viewer.gif`, `thread.png` and `compose.png` are recordings of the fictional local fixture, produced by `DISPLAY=:99 doc/record-demo.sh readme` at 1120 × 700 pixels, UTC, English, with the nord theme. Both GIFs use 6 fps and the shared 96-color diff palette without dithering in `scripts/record-readme.sh` at the workspace root. Timeline autoplay is disabled so the GIFs end on still frames; the viewer plays video. The last captured GIF frame is held for 1.5 seconds.
