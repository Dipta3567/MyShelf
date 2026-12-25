# localsend 0.1.0, with limits

This is `packages/core` of https://github.com/readest/localsend, revision
`1609ca7cd5689e10cc4703e7ce178513e5d95b11` (Apache-2.0, see `LICENSE`), the same one that Readest uses.
Unchanged except for `src/http/server/common/collect_to_json.rs`, `src/http/server/v2.rs` and
`src/http/server/v3.rs`. The tests and the example were left out.

**Why a copy:** MyShelf sets its own limits for the length and time of requests from the network. The test is `a_question_without_end_is_refused` in `apps/readest-app/src-tauri/src/localsend/service.rs`.
