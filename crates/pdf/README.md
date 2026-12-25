# pdf 0.10.0, with limits

This is the library `pdf` 0.10.0 by Erlend Langseth and Sebastian Köln (https://github.com/pdf-rs/pdf),
MIT licence, unchanged except for `src/enc.rs`. Its own description is in `README-original.md`.
The examples and tests were left out.

**Why a copy:** MyShelf sets its own limit for what a PDF may unpack, so that it fits into the memory of
a phone. Search for `LARGEST` in `src/enc.rs` to see
the changes. The tests for it are not part of this repository.
