# github-releases-to-markdown
This is a small tool that extracts all the github releases for a given repository,
and then writes one markdown page per release into the specified directory.

The markdown output is design to fit in with Zola.

## Usage
```text
Usage: github-releases-to-markdown --user <USER> --repo <REPO> --output-dir <OUTPUT_DIR>

Options:
      --user <USER>              Github user/organization
      --repo <REPO>              Github repo
      --output-dir <OUTPUT_DIR>  Output directory. Must exist.
  -h, --help                     Print help
```

eg,

```shell
$ mkdir tmp/
$ github-releases-to-markdown --user rustls --repo rustls --output-dir tmp/
wrote 2025-07-29-release-0.23.31.md
(...)
$ head tmp/2025-07-29-release-0.23.31.md
+++
title = "rustls 0.23.31 release"
date = 2025-07-29

[taxonomies]
tags = ["release"]
+++

* Fixes [#2584](https://github.com/rustls/rustls/issues/2584) -- `complete_io()` not making progress when used with non-blocking IO.  This was a regression in 0.23.30 (now yanked).
```

## License
MIT / Apache-2.0
