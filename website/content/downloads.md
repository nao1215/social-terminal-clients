---
title: Downloads
description: How bsky, msky, mstdn and nstr save the pictures and videos of a post, name the files and fall back when the original cannot be fetched.
---

`bsky download POST...`, `msky download NOTE`, `mstdn download STATUS`, and `nstr download NOTE` save attachments as `<author>-<post id>-<n>.<ext>`, starting at 1. Names use portable ASCII: Bluesky uses the handle and record key, Misskey uses the username (including the host for a remote author, with `@` becoming `_`) and note ID, Mastodon uses the account (`@` becomes `_`) and status ID, and Nostr uses the first 12 characters of the npub and first 12 hex characters of the event ID. Identical bytes reuse the existing path; different content uses `stem-2.ext`, `stem-3.ext`, and so on. Text output prints paths; `--json` includes `existing: true` for reused files.

Use `-o DIR` to choose a folder. `bsky author`, `msky author` and `mstdn author` accept `--download`, `-o` and `--filter video`; Bluesky also accepts a directory directly after `--download`. `bsky download -` reads one post URL or URI per stdin line and can be combined with post arguments.

`msky download NOTE` accepts a note ID or URL and also saves files attached to the note it renotes or quotes. For example, `msky download 9abc -o saved --json` saves a local author Alice's first PNG as `saved/alice-9abc-1.png`. Running it again with identical bytes reports `existing: true`; changed bytes use `alice-9abc-1-2.png`. Without `-o`, msky uses `MSKY_DOWNLOAD_DIR`, then the platform `Downloads/msky` folder (usually `~/Downloads/msky`). The limit is 200 MB per file (1 MB = 1,048,576 bytes).

All four clients choose the extension from the first bytes when the format is recognized, then from an allow-listed HTTP Content-Type or declared MIME, and otherwise use `.bin`. Misskey therefore saves WebP bytes as `.webp` even when the post and HTTP response declare JPEG. Original filenames and URL extensions do not override the downloaded bytes. Bluesky still refuses image attachments whose bytes are not a supported picture.

Bluesky downloads original pictures and video blobs from the author's PDS, resolving `did:plc` or `did:web`. It keeps the original only when its bytes match the CID in the post, and gives the DID document lookup one try of at most five seconds. If the original cannot be retrieved or does not match, it falls back to CDN pictures or the highest-bandwidth HLS variant as `.ts`. The full-screen `d` key saves all attachments of the selected post in all four clients, with the same naming and reuse policy and no info file; Bluesky's viewer saves the displayed attachment. Bluesky JSON files carry the blob MIME type when available, and Mastodon derives it from the attachment kind and URL extension.

Bluesky tries the original blob first, then HLS variants in descending bandwidth order, using resolution to break ties. HLS playlists and segments retry HTTP 429, 500, 502, 503, 504, timeouts and connection resets up to three attempts, waiting 0.5 and 1 second. A failed or oversized variant falls back to the next lower quality. Whenever a saved Bluesky file comes from the CDN or HLS instead of the original blob, a notice identifies the copy and explains why the original was unavailable. This includes the highest HLS variant and direct media playlists. A lower HLS quality adds a separate notice. CLI notices go to stderr in text and JSON modes; JSON includes `variant` (resolution, or bandwidth when no resolution is listed; null for original blobs and direct media playlists). The full-screen client shows the same fallback notice. Failures identify the post, file number, variant and failed segment without exposing signed segment URLs.

The default Bluesky download limit is 200 MB per file (1 MB = 1,048,576 bytes), including the original blob and joined HLS segments. `bsky download POST --max-size 500` and `bsky author ACTOR --download --max-size 500` change it for that command; values must be integers from 1 to 4096. The full-screen `d` uses 200 MB and suggests `bsky download --max-size MB` when a larger file cannot be saved.

`download` saves a post's pictures and video where `d` does in the full-screen client. For nstr this is the platform `Downloads/nstr` folder (usually `~/Downloads/nstr`); `download -o DIR` chooses another folder, and full-screen confirmations show the saved filenames and folder.

## Links

The `download` command also saves what a post links to when the address is the file itself, served as `image/*` or `video/*`: `<author>-<post id>-link<n>.<ext>`, counting the post's web links from 1, under the same size limit. Bluesky and Mastodon also save the picture of the link card as `<author>-<post id>-card.<ext>`; Misskey notes and Nostr events carry no card. A web page, a video site such as YouTube, a file over the limit, or a link that cannot be read is kept as a link: `--json` prints `{"postId", "type": "link", "url", "reason"}` with the reason `page`, `local`, `too-large` or `failed`, and text output prints nothing for it.

A link is never asked for when it, or a redirect on the way, names a loopback, private, link-local or carrier-grade NAT address, or a name that resolves to one: a post someone else wrote cannot make your computer reach your own network. Only the headers of a page are read. The full-screen `d` key saves attachments only.

## Post metadata

`bsky download`, `msky download`, `mstdn download` and `nstr download` accept `--info` to save `<author>-<post id>.json` with the URI/URL, author, creation time, text and the post's web links (`links`). `bsky author` and `mstdn author` also accept `--info` when saving attachments.
