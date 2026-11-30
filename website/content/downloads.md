---
title: Downloads
description: How bsky, mstdn and nstr save the pictures and videos of a post, name the files and fall back when the original cannot be fetched.
---

`bsky download POST...`, `mstdn download STATUS`, and `nstr download NOTE` save attachments as `<author>-<post id>-<n>.<ext>`, starting at 1. Names use portable ASCII: Bluesky uses the handle and record key, Mastodon uses the account (`@` becomes `_`) and status ID, and Nostr uses the first 12 characters of the npub and first 12 hex characters of the event ID. Identical bytes reuse the existing path; different content uses `stem-2.ext`, `stem-3.ext`, and so on. Text output prints paths; `--json` includes `existing: true` for reused files.

Use `-o DIR` to choose a folder and `--info` to save `<author>-<post id>.json` with the URI/URL, author, creation time and text. `bsky author` and `mstdn author` accept `--download`, `-o`, `--filter video` and `--info`; Bluesky also accepts a directory directly after `--download`. `bsky download -` reads one post URL or URI per stdin line and can be combined with post arguments.

Bluesky downloads original pictures and video blobs from the author's PDS, resolving `did:plc` or `did:web`. It keeps the original only when its bytes match the CID in the post, and gives the DID document lookup one try of at most five seconds. If the original cannot be retrieved or does not match, it falls back to CDN pictures or the highest-bandwidth HLS variant as `.ts`. The full-screen `d` key saves all attachments of the selected post in these three clients, with the same naming and reuse policy and no info file; Bluesky's viewer saves the displayed attachment. Bluesky JSON files carry the blob MIME type when available, and Mastodon derives it from the attachment kind and URL extension.

Bluesky tries the original blob first, then HLS variants in descending bandwidth order, using resolution to break ties. HLS playlists and segments retry HTTP 429, 500, 502, 503, 504, timeouts and connection resets up to three attempts, waiting 0.5 and 1 second. A failed or oversized variant falls back to the next lower quality. CLI fallback notices go to stderr in text and JSON modes; JSON includes `variant` (resolution, or bandwidth when no resolution is listed; null for original blobs and direct media playlists). The full-screen client shows the same fallback notice. Failures identify the post, file number, variant and failed segment without exposing signed segment URLs.

The default Bluesky download limit is 200 MB per file (1 MB = 1,048,576 bytes), including the original blob and joined HLS segments. `bsky download POST --max-size 500` and `bsky author ACTOR --download --max-size 500` change it for that command; values must be integers from 1 to 4096. The full-screen `d` uses 200 MB and suggests `bsky download --max-size MB` when a larger file cannot be saved.

`download` saves a post's pictures and video where `d` does in the full-screen client. For nstr this is the platform `Downloads/nstr` folder (usually `~/Downloads/nstr`); `download -o DIR` chooses another folder, and full-screen confirmations show the saved filenames and folder.
