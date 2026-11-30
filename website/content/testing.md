---
title: Testing
description: How bsky, msky, mstdn and nstr are tested.
---

| Technique | What it checks | Clients |
|---|---|---|
| Unit tests | Functions against cases written by hand | All four |
| Property-based tests | Text wrapping and cutting with any emoji and width | All four |
| End-to-end tests ([atago](https://github.com/nao1215/atago)) | The release binary's screens, pictures, requests and files on Linux, macOS and Windows | All four |
| Fuzzing | Malformed videos, posts, web pages and protocol messages | All four |
| Mutation tests | Code the tests run without checking its result | All four |
| Benchmarks ([himorime](https://github.com/nao1215/himorime)) | Start-up time, command time and memory | All four |

## Contributing

Each client is a crate in `crates/`, and `crates/terminal-kit` holds the code they share. [CONTRIBUTING.md](https://github.com/nao1215/social-terminal-clients/blob/main/CONTRIBUTING.md) lists the checks. The unit tests of every crate:

```sh
just test
```

The end-to-end tests of every client, which need atago:

```sh
just e2e
```
