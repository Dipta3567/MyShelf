# Third-party licences

MyShelf as a whole is under the [GNU Affero General Public License, version 3](LICENSE), because it is a changed version of [Readest](https://github.com/readest/readest) `v0.12.26` (Copyright Bilingify LLC and the contributors of Readest). It contains the work of many other people. This file names it, with its licences. All copyright notices inside the source files stay as they were.

The lists were made on 25 December 2026 from the lock files and from the licence files inside the packages. The addresses link to each project. E-mail addresses were left out.

## Do these licences fit the AGPL-3.0?

| Licence | Fits | Note |
|---|---|---|
| MIT, BSD, ISC, Zlib, 0BSD, MIT-0, Unlicense, CC0, Boost, Unicode, BlueOak, AFL "or BSD", CDLA-Permissive | Yes | Permissive. The notices must stay |
| Apache-2.0 | Yes | Fits version 3 of the GPL family |
| MPL-2.0 | Yes | Its section 3.3 allows it. The files stay under the MPL-2.0. They are used unchanged, and their source is on crates.io and npm under the versions below |
| LGPL-3.0-or-later (`sharp` for Windows) | Yes | Only a tool on the PC of the builder. It is not inside MyShelf |
| IJG (part of a JPEG package) | Yes | This software is based in part on the work of the Independent JPEG Group |
| AGPL-3.0 (`js-mdict`) | Yes | The same licence |
| CC-BY-4.0 (`caniuse-lite`) | Yes | Data for building. Source: caniuse.com |
| SIL Open Font License 1.1 (fonts) | Yes | Fonts beside the program stay under their own licence. They may not be sold alone |
| CC BY-SA 3.0 and 4.0 (word lists) | Yes, as separate data files | They are not program code and not mixed with it. They stay under CC BY-SA |

This is a careful check, not advice from a lawyer.

## Parts that are copied into this repository or linked as submodules

| Part | From | Licence | Changed |
|---|---|---|---|
| Nearly everything in `apps`, `docker`, `fastlane`, `nix`, `patches`, `data` | [Readest](https://github.com/readest/readest) `v0.12.26`, Bilingify LLC and contributors | AGPL-3.0 | Yes, in December 2026. See `UPSTREAM_CHANGES.md` |
| `packages/foliate-js` | [Readest's copy](https://github.com/readest/foliate-js) of foliate-js, Copyright (c) 2022 John Factotum | MIT | No |
| `packages/js-mdict` | [readest/js-mdict](https://github.com/readest/js-mdict) | AGPL-3.0 | No |
| `packages/simplecc-wasm` | [readest/simplecc-wasm](https://github.com/readest/simplecc-wasm), Copyright (c) 2021 fengkx. Contains data of [OpenCC](https://github.com/BYVoid/OpenCC) | MIT, OpenCC: Apache-2.0 | No |
| `packages/qcms` | [mozilla/pdf.js.qcms](https://github.com/mozilla/pdf.js.qcms) | MIT | No |
| `packages/tauri` | [Readest's copy](https://github.com/readest/tauri) of Tauri, Copyright Tauri Programme within The Commons Conservancy | Apache-2.0 or MIT | No |
| `packages/swift-rs` | [swift-rs](https://github.com/Brendonovich/swift-rs), as it came with Readest | MIT or Apache-2.0 | No |
| `tauri-plugin-turso`, `tauri-plugin-webview-upgrade` | [readest/tauri-plugin-turso](https://github.com/readest/tauri-plugin-turso), [readest/tauri-plugin-webview-upgrade](https://github.com/readest/tauri-plugin-webview-upgrade) | MIT | No |
| `crates/pdf` | [pdf](https://github.com/pdf-rs/pdf) 0.10.0 by Erlend Langseth and Sebastian Köln | MIT | Yes, in December 2026. See its `README.md` |
| `crates/localsend` | [readest/localsend](https://github.com/readest/localsend), revision `1609ca7`, a copy of [LocalSend](https://github.com/localsend/localsend) | Apache-2.0 | Yes, in December 2026. See its `README.md` |
| Page flip (`pageFlipModel.ts`, `PageFlipModel.kt`, `PageFlipModel.swift`) | Copyright (c) 2026 yum, as it came with Readest | MIT, the text is in the files | No |
| PDF.js in `public/vendor/pdfjs` (made while building) | [Mozilla](https://github.com/mozilla/pdf.js) | Apache-2.0. JBIG2, OpenJPEG, qcms, Foxit and Liberation fonts: the texts are in the same folder | No |

## Fonts

All are under the SIL Open Font License 1.1.

| Font | Copyright | Licence file |
|---|---|---|
| Bitter | 2011 The Bitter Project Authors | `apps/readest-app/public/fonts/books/Bitter-OFL.txt` |
| Literata | 2017 The Literata Project Authors | `Literata-OFL.txt` in the same folder |
| Merriweather | 2024 The Merriweather Project Authors, with Reserved Font Name "Merriweather" | `Merriweather-OFL.txt` |
| Noto Sans | 2022 The Noto Project Authors | `NotoSans-OFL.txt` |
| Noto Sans Bengali, Noto Serif Bengali | 2025 The Noto Project Authors | `NotoSansBengali-OFL.txt`, `NotoSerifBengali-OFL.txt` |
| OpenDyslexic | 2019 Abbie Gonzalez | `OpenDyslexic-OFL.txt` |
| Open Sans | 2020 The Open Sans Project Authors | `OpenSans-OFL.txt` |
| Roboto | 2011 The Roboto Project Authors | `Roboto-OFL.txt` |
| Vollkorn | 2018 The Vollkorn Project Authors | `Vollkorn-OFL.txt` |
| Inter (`public/fonts/InterVariable*.woff2`) | 2016 The Inter Project Authors (https://github.com/rsms/inter) | The text at the end of this file |

## Word lists, pictures and sounds

| Part | Source and licence |
|---|---|
| Word Lens lists (`apps/readest-app/public/wordlens`) | ECDICT (MIT), CC-CEDICT, WikDict, Wiktionary and FrequencyWords (CC BY-SA 3.0 or 4.0). Details: [ATTRIBUTION.md](apps/readest-app/public/wordlens/ATTRIBUTION.md) in that folder |
| Page backgrounds, bird and cricket sounds, a film of leaves (`public/images`, `public/assets`) | They came with Readest `v0.12.26`. Readest names no separate source or licence for them |
| Dictionaries and books in the tests (`apps/readest-app/src/__tests__/fixtures`) | They came with Readest. For example FreeDict (GPL). They are not inside the app |
| MyShelf's icon | Made for MyShelf |

The name and the logo of Readest belong to their owners. MyShelf has no connection to them.

## Rust packages (713)

In the Windows program, the Android app or both. Exact versions: `Cargo.lock`.

| Package | Version | Licence | Copyright |
|---|---|---|---|
| [adler2](https://github.com/oyvindln/adler2) | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | Copyright (C) Jonas Schievink; (c) You must retain, in the Source form of any Derivative Works |
| [adler32](https://github.com/remram44/adler32-rs) | 1.2.0 | Zlib | (C) 2016 Remi Rampin and adler32-rs contributors; (C) 1995-2017 Jean-loup Gailly and Mark Adler |
| [aead](https://github.com/RustCrypto/traits) | 0.5.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 The RustCrypto Project Developers; Copyright (c) 2019 MobileCoin, LLC |
| [aegis](https://github.com/jedisct1/rust-aegis) | 0.9.15 | MIT | Copyright (c) 2020-2026 Frank Denis |
| [aes](https://github.com/RustCrypto/block-ciphers) | 0.8.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018 Artyom Pavlov |
| [aes](https://github.com/RustCrypto/block-ciphers) | 0.9.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2024 The RustCrypto Project Developers; Copyright (c) 2018 Artyom Pavlov |
| [aes-gcm](https://github.com/RustCrypto/AEADs) | 0.10.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 The RustCrypto Project Developers |
| [aho-corasick](https://github.com/BurntSushi/aho-corasick) | 1.1.5 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant |
| [alloc-no-stdlib](https://github.com/dropbox/rust-alloc-no-stdlib) | 2.0.4 | BSD-3-Clause | Copyright (c) 2016 Dropbox, Inc. |
| [alloc-stdlib](https://github.com/dropbox/rust-alloc-no-stdlib) | 0.2.4 | BSD-3-Clause | Authors: Daniel Reiter Horn |
| [allocator-api2](https://github.com/zakarumych/allocator-api2) | 0.2.21 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [android_log-sys](https://github.com/rust-mobile/android_log-sys-rs) | 0.3.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2016 The android_log_sys Developers; Copyright (c) 2016 The android_log_sys Developers |
| [android_logger](https://github.com/rust-mobile/android_logger-rs) | 0.15.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2016 The android_logger Developers; Copyright (c) 2016 The android_logger Developers |
| [android_system_properties](https://github.com/nical/android_system_properties) | 0.1.6 | MIT OR Apache-2.0 | Copyright 2016 Nicolas Silva; Copyright (c) 2013 Nicolas Silva |
| [anstream](https://github.com/rust-cli/anstyle.git) | 1.0.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [anstyle](https://github.com/rust-cli/anstyle.git) | 1.0.14 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [anstyle-parse](https://github.com/rust-cli/anstyle.git) | 1.0.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [anstyle-query](https://github.com/rust-cli/anstyle.git) | 1.1.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [anstyle-wincon](https://github.com/rust-cli/anstyle.git) | 3.0.11 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [anyhow](https://github.com/dtolnay/anyhow) | 1.0.104 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [arboard](https://github.com/1Password/arboard) | 3.6.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2022 The Arboard contributors |
| [arc-swap](https://github.com/vorner/arc-swap) | 1.9.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 arc-swap developers |
| [arrayvec](https://github.com/bluss/arrayvec) | 0.7.9 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Ulrik Sverdrup "bluss" 2015-2023 |
| [asn1-rs](https://github.com/rusticata/asn1-rs.git) | 0.7.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Pierre Chifflier |
| [asn1-rs-derive](https://github.com/rusticata/asn1-rs.git) | 0.6.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Pierre Chifflier |
| [asn1-rs-impl](https://github.com/rusticata/asn1-rs.git) | 0.2.0 | MIT/Apache-2.0 | Authors: Pierre Chifflier |
| [async-trait](https://github.com/dtolnay/async-trait) | 0.1.92 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [atomic-waker](https://github.com/smol-rs/atomic-waker) | 1.1.2 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors |
| [base64](https://github.com/marshallpierce/rust-base64) | 0.22.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 Alice Maz |
| [base64](https://github.com/marshallpierce/rust-base64) | 0.23.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2025 Alice Maz, Marshall Pierce |
| [base64ct](https://github.com/RustCrypto/formats) | 1.8.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 Steve "Sc00bz" Thomas (steve at tobtu dot com); Copyright (c) 2021-2025 The RustCrypto Project Developers |
| [battery](https://github.com/svartalf/rust-battery) | 0.7.8 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019-NOW svartalf &lt;https://svartalf.info>; Copyright (c) 2019 svartalf &lt;https://svartalf.info> |
| [bigdecimal](https://github.com/akubera/bigdecimal-rs) | 0.4.10 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2023 The BigDecimal-rs Contributors; Copyright (c) 2023 The BigDecimal-rs Contributors |
| [bincode](https://github.com/servo/bincode) | 1.3.3 | MIT | Copyright (c) 2014 Ty Overby |
| [bit-set](https://github.com/contain-rs/bit-set) | 0.8.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2023 The Rust Project Developers |
| [bit-vec](https://github.com/contain-rs/bit-vec) | 0.8.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2023 The Rust Project Developers |
| [bit-vec](https://github.com/contain-rs/bit-vec) | 0.9.1 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2023 The Rust Project Developers |
| [bitflags](https://github.com/bitflags/bitflags) | 1.3.2 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [bitflags](https://github.com/bitflags/bitflags) | 2.13.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [bitpacking](https://github.com/quickwit-oss/bitpacking) | 0.9.3 | MIT | Copyright (c) 2016 Paul Masurel |
| [blake2s_simd](https://github.com/oconnor663/blake2_simd) | 1.0.5 | MIT | Authors: Jack O'Connor |
| [block-buffer](https://github.com/RustCrypto/utils) | 0.10.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2019 The RustCrypto Project Developers |
| [block-buffer](https://github.com/RustCrypto/utils) | 0.12.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2025 The RustCrypto Project Developers |
| [block-padding](https://github.com/RustCrypto/utils) | 0.3.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2019 The RustCrypto Project Developers |
| [bon](https://github.com/elastio/bon) | 3.10.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2024 Elastio Software Inc |
| [bon-macros](https://github.com/elastio/bon) | 3.10.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2024 Elastio Software Inc |
| [branches](https://github.com/fereidani/branches) | 0.4.6 | MIT | Copyright (c) 2023 Khashayar Fereidani |
| [brotli](https://github.com/dropbox/rust-brotli) | 8.0.4 | BSD-3-Clause AND MIT | Copyright (c) 2016 Dropbox, Inc.; Copyright (c) 2009, 2010, 2013-2016 by the Brotli Authors. |
| [brotli-decompressor](https://github.com/dropbox/rust-brotli-decompressor) | 5.0.3 | BSD-3-Clause/MIT | Copyright (c) 2016 Dropbox, Inc. |
| [bs58](https://github.com/Nullus157/bs58-rs) | 0.5.1 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 The roaring-rs developers. |
| [bumpalo](https://github.com/fitzgen/bumpalo) | 3.20.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 Nick Fitzgerald |
| [bytemuck](https://github.com/Lokathor/bytemuck) | 1.25.2 | Zlib OR Apache-2.0 OR MIT | Copyright (c) 2019 Daniel "Lokathor" Gee. |
| [bytemuck_derive](https://github.com/Lokathor/bytemuck) | 1.12.0 | Zlib OR Apache-2.0 OR MIT | Copyright (c) 2019 Daniel "Lokathor" Gee. |
| [byteorder](https://github.com/BurntSushi/byteorder) | 1.5.0 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant |
| [byteorder-lite](https://github.com/image-rs/byteorder-lite) | 0.1.0 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant |
| [bytes](https://github.com/tokio-rs/bytes) | 1.12.1 | MIT | Copyright (c) 2018 Carl Lerche |
| [camino](https://github.com/camino-rs/camino) | 1.2.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [cargo-platform](https://github.com/rust-lang/cargo) | 0.1.9 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [cargo_metadata](https://github.com/oli-obk/cargo_metadata) | 0.19.2 | MIT | Authors: Oliver Schneider |
| [cbc](https://github.com/RustCrypto/block-modes) | 0.1.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2022 RustCrypto Developers; Copyright (c) 2018 Artyom Pavlov |
| [census](https://github.com/quickwit-inc/census) | 0.4.2 | MIT | Copyright (c) 2018 by Quickwit, Inc. |
| [cesu8](https://github.com/emk/cesu8-rs) | 1.1.0 | Apache-2.0/MIT | Copyright (C) 2000-2010 Julian Seward.  All rights; Copyright (c) 2003-2013 University of Illinois at; Copyright (c) 2009-2014 by the contributors listed in; Copyright (C) 2008-2010 Tachyon Technologies.; Copyright (c) 2008, Natacha Porté; Copyright (c) 2011, Vicent Martí |
| [cfb](https://github.com/mdsteele/rust-cfb) | 0.14.0 | MIT | Copyright (c) 2017 Matthew D. Steele |
| [cfb](https://github.com/mdsteele/rust-cfb) | 0.7.3 | MIT | Copyright (c) 2017 Matthew D. Steele |
| [cfg-if](https://github.com/rust-lang/cfg-if) | 1.0.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 Alex Crichton |
| [cfg_block](https://github.com/pluots/cfg_block) | 0.1.1 | Apache-2.0 | Copyright 2022 Trevor Gross |
| [chacha20](https://github.com/RustCrypto/stream-ciphers) | 0.10.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019-2026 The RustCrypto Project Developers |
| [chardetng](https://github.com/hsivonen/chardetng) | 1.0.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright Mozilla Foundation |
| [chrono](https://github.com/chronotope/chrono) | 0.4.45 | MIT OR Apache-2.0 | Copyright (c) 2014, Kang Seonghoon.; (c) You must retain, in the Source form of any Derivative Works |
| [cipher](https://github.com/RustCrypto/traits) | 0.4.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016-2020 RustCrypto Developers |
| [cipher](https://github.com/RustCrypto/traits) | 0.5.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016-2025 RustCrypto Developers |
| [clap](https://github.com/clap-rs/clap) | 4.6.6 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [clap_builder](https://github.com/clap-rs/clap) | 4.6.6 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [clap_lex](https://github.com/clap-rs/clap) | 1.1.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [clipboard-win](https://github.com/DoumanAsh/clipboard-win) | 5.4.1 | BSL-1.0 | Authors: Douman |
| [cmov](https://github.com/RustCrypto/utils) | 0.5.4 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2022-2026 The RustCrypto Project Developers |
| [color_quant](https://github.com/image-rs/color_quant.git) | 1.1.0 | MIT | Copyright (c) 2016 PistonDevelopers |
| [colorchoice](https://github.com/rust-cli/anstyle.git) | 1.0.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [combine](https://github.com/Marwes/combine) | 4.6.8 | MIT | Copyright (c) 2015 Markus Westerlind |
| [const-oid](https://github.com/RustCrypto/formats) | 0.10.2 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020-2026 The RustCrypto Project Developers |
| [const-oid](https://github.com/RustCrypto/formats/tree/master/const-oid) | 0.9.6 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020-2022 The RustCrypto Project Developers |
| [constant_time_eq](https://github.com/cesarb/constant_time_eq) | 0.4.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [cookie](https://github.com/SergioBenitez/cookie-rs) | 0.18.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2017 Sergio Benitez; Copyright 2014 Alex Chricton; Copyright (c) 2017 Sergio Benitez; Copyright (c) 2014 Alex Crichton |
| [cookie_store](https://github.com/pfernie/cookie_store) | 0.22.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 |
| [core_detect](https://github.com/thomcc/core_detect) | 1.0.0 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017-2020 The Rust Project Developers |
| [cpubits](https://github.com/RustCrypto/utils) | 0.1.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2023-2026 The RustCrypto Project Developers |
| [cpufeatures](https://github.com/RustCrypto/utils) | 0.2.17 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020-2025 The RustCrypto Project Developers |
| [cpufeatures](https://github.com/RustCrypto/utils) | 0.3.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020-2026 The RustCrypto Project Developers |
| [crc32c](https://github.com/zowens/crc32c) | 0.6.8 | Apache-2.0/MIT | Authors: Zack Owens |
| [crc32fast](https://github.com/srijs/rust-crc32fast) | 1.5.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018 Sam Rijs, Alex Crichton and contributors |
| [crossbeam-channel](https://github.com/crossbeam-rs/crossbeam) | 0.5.17 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 The Crossbeam Project Developers; Copyright (c) 2009 The Go Authors. All rights reserved. |
| [crossbeam-deque](https://github.com/crossbeam-rs/crossbeam) | 0.8.8 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 The Crossbeam Project Developers |
| [crossbeam-epoch](https://github.com/crossbeam-rs/crossbeam) | 0.9.21 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 The Crossbeam Project Developers |
| [crossbeam-skiplist](https://github.com/crossbeam-rs/crossbeam) | 0.1.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 The Crossbeam Project Developers |
| [crossbeam-utils](https://github.com/crossbeam-rs/crossbeam) | 0.8.23 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 The Crossbeam Project Developers |
| [crunchy](https://github.com/eira-fransham/crunchy) | 0.2.4 | MIT | Copyright 2017-2023 Eira Fransham. |
| [crypto-common](https://github.com/RustCrypto/traits) | 0.1.7 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2021 RustCrypto Developers |
| [crypto-common](https://github.com/RustCrypto/traits) | 0.2.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2021-2026 RustCrypto Developers |
| [cssparser](https://github.com/servo/rust-cssparser) | 0.36.0 | MPL-2.0 | (c) under Patent Claims infringed by Covered Software in the absence of |
| [cssparser](https://github.com/servo/rust-cssparser) | 0.37.0 | MPL-2.0 | (c) under Patent Claims infringed by Covered Software in the absence of |
| [cssparser-macros](https://github.com/servo/rust-cssparser) | 0.6.1 | MPL-2.0 | (c) under Patent Claims infringed by Covered Software in the absence of |
| [cssparser-macros](https://github.com/servo/rust-cssparser) | 0.7.0 | MPL-2.0 | (c) under Patent Claims infringed by Covered Software in the absence of |
| [ctor](https://github.com/mmastrac/rust-ctor) | 0.8.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works |
| [ctor](https://github.com/mmastrac/linktime) | 1.0.13 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works |
| [ctor-proc-macro](https://github.com/mmastrac/rust-ctor) | 0.0.7 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works |
| [ctr](https://github.com/RustCrypto/block-modes) | 0.9.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2022 RustCrypto Developers; Copyright (c) 2018 Artyom Pavlov |
| [ctutils](https://github.com/RustCrypto/utils) | 0.4.9 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2025-2026 The RustCrypto Project Developers |
| [curve25519-dalek](https://github.com/dalek-cryptography/curve25519-dalek/tree/main/curve25519-dalek) | 5.1.0 | BSD-3-Clause | Copyright (c) 2016-2021 isis agora lovecruft. All rights reserved.; Copyright (c) 2016-2021 Henry de Valence. All rights reserved.; Copyright (c) 2025-2026 The Beneficial AI Foundation. All rights reserved. |
| [curve25519-dalek-derive](https://github.com/dalek-cryptography/curve25519-dalek) | 0.1.1 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [darling](https://github.com/TedDriggs/darling) | 0.23.0 | MIT | Copyright (c) 2017 Ted Driggs |
| [darling](https://github.com/TedDriggs/darling) | 0.24.1 | MIT | Copyright (c) 2017 Ted Driggs |
| [darling_core](https://github.com/TedDriggs/darling) | 0.23.0 | MIT | Copyright (c) 2017 Ted Driggs |
| [darling_core](https://github.com/TedDriggs/darling) | 0.24.1 | MIT | Copyright (c) 2017 Ted Driggs |
| [darling_macro](https://github.com/TedDriggs/darling) | 0.23.0 | MIT | Copyright (c) 2017 Ted Driggs |
| [darling_macro](https://github.com/TedDriggs/darling) | 0.24.1 | MIT | Copyright (c) 2017 Ted Driggs |
| [dary_heap](https://github.com/hanmertens/dary_heap) | 0.3.9 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [data-encoding](https://github.com/ia0/data-encoding) | 2.11.1 | MIT | Copyright (c) 2015-2020 Julien Cretin; Copyright (c) 2017-2020 Google Inc. |
| [data-url](https://github.com/servo/rust-url) | 0.3.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2013-2025 The rust-url developers |
| [datasize](https://github.com/casperlabs/datasize-rs) | 0.2.15 | MIT OR Apache-2.0 | Authors: Marc Brinkmann |
| [datasize_derive](https://github.com/casperlabs/datasize-rs) | 0.2.15 | MIT OR Apache-2.0 | Authors: Marc Brinkmann |
| [datasketches](https://github.com/apache/datasketches-rust) | 0.2.0 | Apache-2.0 |  |
| [default-net](https://github.com/shellrow/default-net) | 0.22.0 | MIT | Copyright (c) 2021 shellrow |
| [deflate](https://github.com/image-rs/deflate-rs) | 1.0.0 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 |
| [defmt](https://github.com/knurling-rs/defmt) | 1.1.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Ferrous Systems |
| [defmt-macros](https://github.com/knurling-rs/defmt) | 1.1.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Ferrous Systems |
| [defmt-parser](https://github.com/knurling-rs/defmt) | 1.0.0 | MIT OR Apache-2.0 | Authors: The Knurling-rs developers |
| [der](https://github.com/RustCrypto/formats/tree/master/der) | 0.7.10 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020-2023 The RustCrypto Project Developers |
| [der](https://github.com/RustCrypto/formats) | 0.8.2 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020-2026 The RustCrypto Project Developers |
| [der-parser](https://github.com/rusticata/der-parser.git) | 10.0.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Pierre Chifflier |
| [deranged](https://github.com/jhpratt/deranged) | 0.5.8 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2024 Jacob Pratt et al.; Copyright (c) 2024 Jacob Pratt et al. |
| [derive_more](https://github.com/JelteF/derive_more) | 2.1.1 | MIT | Copyright (c) 2016 Jelte Fennema |
| [derive_more-impl](https://github.com/JelteF/derive_more) | 2.1.1 | MIT | Copyright (c) 2016 Jelte Fennema |
| [digest](https://github.com/RustCrypto/traits) | 0.10.7 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Artyom Pavlov |
| [digest](https://github.com/RustCrypto/traits) | 0.11.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017-2025 RustCrypto Developers; Copyright (c) 2017 Artyom Pavlov |
| [dirs](https://github.com/soc/dirs-rs) | 6.0.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2019 dirs-rs contributors |
| [dirs-sys](https://github.com/dirs-dev/dirs-sys-rs) | 0.5.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2019 dirs-rs contributors |
| [displaydoc](https://github.com/yaahc/displaydoc) | 0.2.7 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [djvu-bitmap](https://github.com/matyushkin/djvu-rs) | 1.0.0-rc.3 | MIT |  |
| [djvu-bzz](https://github.com/matyushkin/djvu-rs) | 1.0.0-rc.3 | MIT |  |
| [djvu-iff](https://github.com/matyushkin/djvu-rs) | 1.0.0-rc.3 | MIT |  |
| [djvu-iw44](https://github.com/matyushkin/djvu-rs) | 1.0.0-rc.3 | MIT |  |
| [djvu-jb2](https://github.com/matyushkin/djvu-rs) | 1.0.0-rc.3 | MIT |  |
| [djvu-pixmap](https://github.com/matyushkin/djvu-rs) | 1.0.0-rc.3 | MIT |  |
| [djvu-rs](https://github.com/matyushkin/djvu-rs) | 1.0.0-rc.3 | MIT | Copyright (c) 2026 Lev Matyushkin |
| [djvu-zp](https://github.com/matyushkin/djvu-rs) | 1.0.0-rc.3 | MIT |  |
| [dlopen2](https://github.com/OpenByteDev/dlopen2) | 0.5.0 | MIT | Copyright (c) 2017 Szymon Wieloch; Copyright (C) 2019 Ahmed Masud; Copyright (C) 2022 OpenByte |
| [document-features](https://github.com/slint-ui/document-features) | 0.2.12 | MIT OR Apache-2.0 | Copyright (c) 2020 Olivier Goffart |
| [dom_query](https://github.com/niklak/dom_query) | 0.27.0 | MIT | Copyright (c) 2023 Mykola Humanov |
| [dom_query](https://github.com/niklak/dom_query) | 0.28.0 | MIT | Copyright (c) 2023 Mykola Humanov |
| [downcast-rs](https://github.com/marcianx/downcast-rs) | 2.0.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020 Ashish Myles and contributors |
| [dpi](https://github.com/rust-windowing/winit) | 0.1.2 | Apache-2.0 AND MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018 Jorge Aparicio; Copyright © 2005-2020 Rich Felker, et al.; Copyright © 1993,2004 Sun Microsystems or; Copyright © 2003-2011 David Schultz or; Copyright © 2003-2009 Steven G. Kargl or |
| [dtoa](https://github.com/dtolnay/dtoa) | 1.0.11 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [dtoa-short](https://github.com/upsuper/dtoa-short) | 0.3.5 | MPL-2.0 | (c) under Patent Claims infringed by Covered Software in the absence of |
| [dtor](https://github.com/mmastrac/rust-ctor) | 0.3.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works |
| [dtor-proc-macro](https://github.com/mmastrac/rust-ctor) | 0.0.6 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works |
| [dunce](https://gitlab.com/kornelski/dunce) | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | Authors: Kornel |
| [dwrote](https://github.com/servo/dwrote-rs) | 0.11.5 | MPL-2.0 | Authors: The Servo Project Developers, Vladimir Vukicevic |
| [dyn-clone](https://github.com/dtolnay/dyn-clone) | 1.0.20 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [ed25519](https://github.com/RustCrypto/signatures) | 3.0.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2022 RustCrypto Developers; Copyright (c) 2018-2026 RustCrypto Developers |
| [ed25519-dalek](https://github.com/dalek-cryptography/curve25519-dalek/tree/main/ed25519-dalek) | 3.0.0 | BSD-3-Clause | Copyright (c) 2017-2019 isis agora lovecruft. All rights reserved. |
| [either](https://github.com/rayon-rs/either) | 1.18.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 |
| [encoding](https://github.com/lifthrasiir/rust-encoding) | 0.2.33 | MIT | Copyright (c) 2013, Kang Seonghoon. |
| encoding-index-japanese | 1.20141219.5 | CC0-1.0 | Authors: Kang Seonghoon |
| encoding-index-korean | 1.20141219.5 | CC0-1.0 | Authors: Kang Seonghoon |
| encoding-index-simpchinese | 1.20141219.5 | CC0-1.0 | Authors: Kang Seonghoon |
| encoding-index-singlebyte | 1.20141219.5 | CC0-1.0 | Authors: Kang Seonghoon |
| encoding-index-tradchinese | 1.20141219.5 | CC0-1.0 | Authors: Kang Seonghoon |
| encoding_index_tests | 0.1.4 | CC0-1.0 | Authors: Kang Seonghoon |
| [encoding_rs](https://github.com/hsivonen/encoding_rs) | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | (c) You must retain, in the Source form of any Derivative Works; Copyright Mozilla Foundation; Copyright © WHATWG (Apple, Google, Mozilla, Microsoft). |
| [env_filter](https://github.com/rust-cli/env_logger) | 0.1.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [env_filter](https://github.com/rust-cli/env_logger) | 2.0.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [env_logger](https://github.com/rust-cli/env_logger) | 0.11.11 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [equivalent](https://github.com/indexmap-rs/equivalent) | 1.0.2 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016--2023 |
| [erased-serde](https://github.com/dtolnay/erased-serde) | 0.4.10 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [errno](https://github.com/lambda-fairy/rust-errno) | 0.3.14 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 Chris Wong |
| [error-code](https://github.com/DoumanAsh/error-code) | 3.4.0 | BSL-1.0 | Authors: Douman |
| [fallible-iterator](https://github.com/sfackler/rust-fallible-iterator) | 0.3.0 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The rust-openssl-verify Developers |
| [fallible-streaming-iterator](https://github.com/sfackler/fallible-streaming-iterator) | 0.1.9 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 The fallible-streaming-iterator Developers |
| [fastbloom](https://github.com/tomtomwombat/fastbloom/) | 0.14.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2023 Thomas Pendock |
| [fastdivide](https://github.com/fulmicoton/fastdivide) | 0.4.2 | zlib-acknowledgement OR MIT | Copyright (C) 2024-Present Paul Masurel |
| [fastrand](https://github.com/smol-rs/fastrand) | 2.5.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works |
| [fax](https://github.com/pdf-rs/fax) | 0.2.7 | MIT | Copyright © 2021 The pdf-rs contributers. |
| [fdeflate](https://github.com/image-rs/fdeflate) | 0.3.7 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [fern](https://github.com/daboross/fern) | 0.7.1 | MIT | Copyright (c) 2014-2017 David Ross |
| [flate2](https://github.com/rust-lang/flate2-rs) | 1.1.10 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014-2026 Alex Crichton |
| [fnv](https://github.com/servo/rust-fnv) | 1.0.7 | Apache-2.0 / MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Contributors |
| [foldhash](https://github.com/orlp/foldhash) | 0.2.0 | Zlib | Copyright (c) 2024 Orson Peters |
| [font-enumeration](https://github.com/tomcur/font-info) | 0.9.0 | MIT OR Apache-2.0 |  |
| [form_urlencoded](https://github.com/servo/rust-url) | 1.2.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2013-2016 The rust-url developers |
| [fs4](https://github.com/al8n/fs4-rs) | 0.13.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The Rust Project Developers |
| [futures](https://github.com/rust-lang/futures-rs) | 0.3.34 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors |
| [futures-channel](https://github.com/rust-lang/futures-rs) | 0.3.34 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors |
| [futures-core](https://github.com/rust-lang/futures-rs) | 0.3.34 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors |
| [futures-executor](https://github.com/rust-lang/futures-rs) | 0.3.34 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors |
| [futures-io](https://github.com/rust-lang/futures-rs) | 0.3.34 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors |
| [futures-macro](https://github.com/rust-lang/futures-rs) | 0.3.34 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors |
| [futures-sink](https://github.com/rust-lang/futures-rs) | 0.3.34 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors |
| [futures-task](https://github.com/rust-lang/futures-rs) | 0.3.34 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors |
| [futures-util](https://github.com/rust-lang/futures-rs) | 0.3.34 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Alex Crichton; Copyright (c) 2017 The Tokio Authors |
| [genawaiter](https://github.com/whatisaphone/genawaiter) | 0.99.1 | MIT | Authors: John Simon |
| [genawaiter-macro](https://github.com/whatisaphone/genawaiter) | 0.99.1 | MIT/Apache-2.0 | Authors: Devin R |
| [generic-array](https://github.com/fizyk20/generic-array.git) | 0.14.7 | MIT | Copyright (c) 2015 Bartłomiej Kamiński |
| [gethostname](https://codeberg.org/swsnr/gethostname.rs.git) | 1.1.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [getrandom](https://github.com/rust-random/getrandom) | 0.2.17 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2024 The rust-random Project Developers; Copyright (c) 2014 The Rust Project Developers |
| [getrandom](https://github.com/rust-random/getrandom) | 0.3.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2025 The rust-random Project Developers; Copyright (c) 2014 The Rust Project Developers |
| [getrandom](https://github.com/rust-random/getrandom) | 0.4.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2026 The rust-random Project Developers; Copyright (c) 2014 The Rust Project Developers |
| [ghash](https://github.com/RustCrypto/universal-hashes) | 0.5.1 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 RustCrypto Developers |
| [gif](https://github.com/image-rs/image-gif) | 0.14.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 nwin |
| [glob](https://github.com/rust-lang/glob) | 0.3.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [h2](https://github.com/hyperium/h2) | 0.4.19 | MIT | Copyright (c) 2017 h2 authors |
| [half](https://github.com/VoidStarKat/half-rs) | 2.7.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [hashbrown](https://github.com/rust-lang/hashbrown) | 0.12.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Amanieu d'Antras |
| [hashbrown](https://github.com/rust-lang/hashbrown) | 0.16.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Amanieu d'Antras |
| [hashbrown](https://github.com/rust-lang/hashbrown) | 0.17.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Amanieu d'Antras |
| [hashlink](https://github.com/djc/hashlink) | 0.12.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [heck](https://github.com/withoutboats/heck) | 0.5.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The Rust Project Developers |
| [hex](https://github.com/KokaKiwi/rust-hex) | 0.4.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2013-2014 The Rust Project Developers.; Copyright (c) 2015-2020 The rust-hex Developers |
| [hkdf](https://github.com/RustCrypto/KDFs/) | 0.12.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015-2018 Vlad Filippov; Copyright (c) 2018-2021 RustCrypto Developers |
| [hmac](https://github.com/RustCrypto/MACs) | 0.12.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Artyom Pavlov |
| [hmac](https://github.com/RustCrypto/MACs) | 0.13.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Artyom Pavlov |
| [html5ever](https://github.com/servo/html5ever) | 0.38.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The html5ever Project Developers |
| [html5ever](https://github.com/servo/html5ever) | 0.39.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The html5ever Project Developers |
| [htmlescape](https://github.com/veddan/rust-htmlescape) | 0.3.1 | Apache-2.0 / MIT / MPL-2.0 | Authors: Viktor Dahl |
| [http](https://github.com/hyperium/http) | 1.5.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2017 http-rs authors; Copyright (c) 2017 http-rs authors |
| [http-body](https://github.com/hyperium/http-body) | 1.1.0 | MIT | Copyright (c) 2019-2026 Sean McArthur & Hyper Contributors |
| [http-body-util](https://github.com/hyperium/http-body) | 0.1.5 | MIT | Copyright (c) 2019-2026 Sean McArthur & Hyper Contributors |
| [http-range](https://github.com/bancek/rust-http-range.git) | 0.1.5 | MIT | Copyright (c) 2016 Luka Zakrajšek |
| [httparse](https://github.com/seanmonstar/httparse) | 1.10.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015-2025 Sean McArthur |
| [httpdate](https://github.com/pyfisch/httpdate) | 1.0.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Pyfisch |
| [hybrid-array](https://github.com/RustCrypto/hybrid-array) | 0.4.14 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2022-2026 The RustCrypto Project Developers |
| [hyper](https://github.com/hyperium/hyper) | 1.11.1 | MIT | Copyright (c) 2014-2026 Sean McArthur |
| [hyper-rustls](https://github.com/rustls/hyper-rustls) | 0.27.9 | Apache-2.0 OR ISC OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016, Joseph Birr-Pixton; Copyright (c) 2016 Joseph Birr-Pixton |
| [hyper-util](https://github.com/hyperium/hyper-util) | 0.1.20 | MIT | Copyright (c) 2023-2025 Sean McArthur |
| [iana-time-zone](https://github.com/strawlab/iana-time-zone) | 0.1.65 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2020 Andrew Straw; Copyright (c) 2020 Andrew D. Straw |
| [ico](https://github.com/mdsteele/rust-ico) | 0.5.0 | MIT | Copyright (c) 2018 Matthew D. Steele |
| [icu_collections](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [icu_locale_core](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [icu_normalizer](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [icu_normalizer_data](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [icu_properties](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [icu_properties_data](https://github.com/unicode-org/icu4x) | 2.3.0 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [icu_provider](https://github.com/unicode-org/icu4x) | 2.3.1 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [ident_case](https://github.com/TedDriggs/ident_case) | 1.0.1 | MIT/Apache-2.0 | Authors: Ted Driggs |
| [idna](https://github.com/servo/rust-url/) | 1.1.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2013-2025 The rust-url developers |
| [idna_adapter](https://github.com/hsivonen/idna_adapter) | 1.2.2 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) The rust-url developers |
| [if-addrs](https://github.com/messense/if-addrs) | 0.15.0 | MIT OR BSD-3-Clause | Copyright 2018 MaidSafe.net limited.; Copyright 2020 messense |
| [image](https://github.com/image-rs/image) | 0.25.10 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [image-webp](https://github.com/image-rs/image-webp) | 0.2.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [imagesize](https://github.com/Roughsketch/imagesize) | 0.14.0 | MIT | Copyright (c) 2017 Maiddog |
| [indexmap](https://github.com/bluss/indexmap) | 1.9.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016--2017 |
| [indexmap](https://github.com/indexmap-rs/indexmap) | 2.14.2 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016--2017 |
| [infer](https://github.com/bojand/infer) | 0.19.0 | MIT | Copyright (c) 2019 Bojan |
| [infer](https://github.com/bojand/infer) | 0.22.0 | MIT | Copyright (c) 2019 Bojan |
| [inout](https://github.com/RustCrypto/utils) | 0.1.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2022 The RustCrypto Project Developers; Copyright (c) 2022 Artyom Pavlov |
| [inout](https://github.com/RustCrypto/utils) | 0.2.6 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2022-2025 The RustCrypto Project Developers; Copyright (c) 2022 Artyom Pavlov |
| [intrusive-collections](https://github.com/Amanieu/intrusive-rs) | 0.9.7 | Apache-2.0/MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Amanieu d'Antras |
| [inventory](https://github.com/dtolnay/inventory) | 0.3.24 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [ipnet](https://github.com/krisprice/ipnet) | 2.12.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2017 Juniper Networks, Inc. |
| [is-docker](https://github.com/TheLarkInn/is-docker) | 0.2.0 | MIT | Copyright (c) 2023 Sean Larkin |
| [is-wsl](https://github.com/TheLarkInn/is-wsl) | 0.4.0 | MIT | Copyright (c) 2023 Sean Larkin |
| [is_terminal_polyfill](https://github.com/polyfill-rs/is_terminal_polyfill) | 1.70.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [istring](https://github.com/s3bk/istring) | 0.3.4 | MIT | Copyright 2017 Sebastian Köln |
| [itertools](https://github.com/rust-itertools/itertools) | 0.13.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 |
| [itertools](https://github.com/rust-itertools/itertools) | 0.14.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 |
| [itoa](https://github.com/dtolnay/itoa) | 1.0.18 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [jiff](https://github.com/BurntSushi/jiff) | 0.2.35 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant |
| [jiff-core](https://github.com/BurntSushi/jiff) | 0.1.0 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant |
| [jiff-tzdb](https://github.com/BurntSushi/jiff) | 0.1.8 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant |
| [jiff-tzdb-platform](https://github.com/BurntSushi/jiff) | 0.1.3 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant |
| [jni](https://github.com/jni-rs/jni-rs) | 0.21.1 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Prevoty, Inc. and jni-rs contributors |
| [jni](https://github.com/jni-rs/jni-rs) | 0.22.4 | MIT OR Apache-2.0 | Authors: jni team |
| [jni-macros](https://github.com/jni-rs/jni-rs) | 0.22.4 | MIT OR Apache-2.0 |  |
| [jni-sys](https://github.com/jni-rs/jni-sys) | 0.3.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The rust-jni-sys Developers |
| [jni-sys](https://github.com/jni-rs/jni-sys) | 0.4.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The rust-jni-sys Developers |
| [jni-sys-macros](https://github.com/jni-rs/jni-sys) | 0.4.1 | MIT OR Apache-2.0 | Authors: Robert Bragg |
| [jpeg-decoder](https://github.com/image-rs/jpeg-decoder) | 0.3.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 The jpeg-decoder Developers |
| [jpeg-encoder](https://github.com/vstroebel/jpeg-encoder) | 0.7.1 | (MIT OR Apache-2.0) AND IJG | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2021 Volker Ströbel |
| [json-patch](https://github.com/idubrov/json-patch) | 3.0.1 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Ivan Dubrov |
| [json-patch](https://github.com/idubrov/json-patch) | 4.2.0 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Ivan Dubrov |
| [jsonptr](https://github.com/chanced/jsonptr) | 0.6.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2024 Chance Dinkins; Copyright (c) 2022 Chance Dinkins |
| [jsonptr](https://github.com/chanced/jsonptr) | 0.7.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2024 Chance Dinkins; Copyright (c) 2022 Chance Dinkins |
| [keyboard-types](https://github.com/pyfisch/keyboard-types) | 0.7.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Pyfisch |
| [keyring-core](https://github.com/open-source-cooperative/keyring-core.git) | 1.0.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright [2017] [keyring developers]; Copyright (c) 2016 keyring Developers |
| [lazy_static](https://github.com/rust-lang-nursery/lazy-static.rs) | 1.5.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2010 The Rust Project Developers |
| [levenshtein_automata](https://github.com/tantivy-search/levenshtein-automata) | 0.2.1 | MIT | Copyright (c) 2018 Paul Masurel |
| [libc](https://github.com/rust-lang/libc) | 0.2.192 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) The Rust Project Developers |
| [libchm](https://github.com/trypsynth/libchm) | 0.3.1 | MIT | Copyright (c) 2025-2026 Quin Gillespie |
| [libflate](https://github.com/sile/libflate) | 2.3.1 | MIT | Copyright (c) 2016 Takeru Ohta |
| [libflate_lz77](https://github.com/sile/libflate) | 2.3.0 | MIT | Copyright (c) 2016 Takeru Ohta |
| [libloading](https://github.com/nagisa/rust_libloading/) | 0.8.9 | ISC | Copyright © 2015, Simonas Kazlauskas |
| [libm](https://github.com/rust-lang/compiler-builtins) | 0.2.16 | MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018 Jorge Aparicio; Copyright © 2005-2020 Rich Felker, et al.; Copyright © 1993,2004 Sun Microsystems or; Copyright © 2003-2011 David Schultz or; Copyright © 2003-2009 Steven G. Kargl or |
| [libsqlite3-sys](https://github.com/rusqlite/rusqlite) | 0.41.0 | MIT | Copyright (c) 2014 The rusqlite developers |
| [linux-raw-sys](https://github.com/sunfishcode/linux-raw-sys) | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Copyrights in the `linux-raw-sys` project are retained by their contributors.; (c) You must retain, in the Source form of any Derivative Works |
| [litemap](https://github.com/unicode-org/icu4x) | 0.8.3 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [litrs](https://github.com/LukasKalbertodt/litrs) | 1.0.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020 Project Developers |
| [local-ip-address](https://github.com/LeoBorai/local-ip-address) | 0.6.13 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2021 Leo Borai and Contributors; Copyright (c) 2021 Leo Borai and Contributors |
| localsend | 0.1.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2022-2026 Tien Do Nam |
| [lock_api](https://github.com/Amanieu/parking_lot) | 0.4.14 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 The Rust Project Developers |
| [log](https://github.com/rust-lang/log) | 0.4.34 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [lru](https://github.com/jeromefroe/lru-rs.git) | 0.16.4 | MIT | Copyright (c) 2016 Jerome Froelich |
| [lru](https://github.com/jeromefroe/lru-rs.git) | 0.18.4 | MIT | Copyright (c) 2016 Jerome Froelich |
| [lru-slab](https://github.com/Ralith/lru-slab) | 0.1.2 | MIT OR Apache-2.0 OR Zlib | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2024 The lru-slab Developers |
| [lz4_flex](https://github.com/pseitz/lz4_flex) | 0.13.1 | MIT | Copyright (c) 2020 Pascal Seitz |
| [markup5ever](https://github.com/servo/html5ever) | 0.38.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The html5ever Project Developers |
| [markup5ever](https://github.com/servo/html5ever) | 0.39.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The html5ever Project Developers |
| [matchers](https://github.com/hawkw/matchers) | 0.2.0 | MIT | Copyright (c) 2019 Eliza Weisman |
| [md-5](https://github.com/RustCrypto/hashes) | 0.10.6 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2006-2009 Graydon Hoare; Copyright (c) 2009-2013 Mozilla Foundation; Copyright (c) 2016 Artyom Pavlov |
| [md5](https://github.com/stainless-steel/md5) | 0.7.0 | Apache-2.0/MIT | Copyright 2015–2019 The md5 Developers |
| [measure_time](https://github.com/PSeitz/rust_measure_time) | 0.9.0 | MIT | Copyright (c) 2016 The humantime Developers |
| [memalloc](https://github.com/reem/rust-memalloc.git) | 0.1.0 | MIT | Authors: Jonathan Reem |
| [memchr](https://github.com/BurntSushi/memchr) | 2.8.3 | Unlicense OR MIT | Copyright (c) 2015 Andrew Gallant |
| [memmap2](https://github.com/RazrFalcon/memmap2-rs) | 0.9.12 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright [2015] [Dan Burkert]; Copyright (c) 2020 Yevhenii Reizner; Copyright (c) 2015 Dan Burkert |
| [memoffset](https://github.com/Gilnaa/memoffset) | 0.9.1 | MIT | Copyright (c) 2017 Gilad Naaman |
| [miette](https://github.com/zkat/miette) | 7.6.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [miette-derive](https://github.com/zkat/miette) | 7.6.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works that |
| [mime](https://github.com/hyperium/mime) | 0.3.17 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 Sean McArthur |
| [minimal-lexical](https://github.com/Alexhuszagh/minimal-lexical) | 0.2.1 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2009 The Go Authors. All rights reserved. |
| [miniz_oxide](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | 0.8.9 | MIT OR Zlib OR Apache-2.0 | Copyright 2013-2014 RAD Game Tools and Valve Software; Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC; Copyright (c) 2017 Frommi; Copyright (c) 2017-2024 oyvindln; (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020 Frommi |
| [miniz_oxide](https://github.com/Frommi/miniz_oxide/tree/master/miniz_oxide) | 0.9.1 | MIT OR Zlib OR Apache-2.0 | Copyright 2013-2014 RAD Game Tools and Valve Software; Copyright 2010-2014 Rich Geldreich and Tenacious Software LLC; Copyright (c) 2017 Frommi; Copyright (c) 2017-2024 oyvindln; (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020 Frommi |
| [mio](https://github.com/tokio-rs/mio) | 1.2.6 | MIT | Copyright (c) 2014 Carl Lerche and other MIO contributors |
| [mobi](https://github.com/vv9k/mobi-rs) | 0.8.0 | MIT | Copyright © 2019-2021 Wojciech Kepka |
| [moxcms](https://github.com/awxkee/moxcms.git) | 0.8.1 | BSD-3-Clause OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2024 Radzivon Bartoshyk; Copyright (c) Radzivon Bartoshyk. All rights reserved. |
| [muda](https://github.com/tauri-apps/muda) | 0.19.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2022-2022 Tauri Programme within The Commons Conservancy |
| [multiversion_no_op](https://github.com/hsivonen/multiversion_no_op) | 1.0.0 | Apache-2.0 OR MIT | Copyright Mozilla Foundation; (c) You must retain, in the Source form of any Derivative Works |
| [murmurhash32](https://github.com/quickwit-inc/murmurhash32) | 0.3.1 | MIT | Copyright (c) 2024 by Quickwit Inc. |
| [ndk](https://github.com/rust-mobile/ndk) | 0.9.0 | MIT OR Apache-2.0 | Authors: The Rust Mobile contributors |
| [ndk-context](https://github.com/rust-windowing/android-ndk-rs) | 0.1.1 | MIT OR Apache-2.0 | Authors: The Rust Windowing contributors |
| [ndk-sys](https://github.com/rust-mobile/ndk) | 0.6.0+11769913 | MIT OR Apache-2.0 | Authors: The Rust Windowing contributors |
| [netlink-packet-core](https://github.com/rust-netlink/netlink-packet-core) | 0.7.0 | MIT | Authors: Corentin Henry |
| [netlink-packet-route](https://github.com/rust-netlink/netlink-packet-route) | 0.17.1 | MIT | Authors: Corentin Henry |
| [netlink-packet-utils](https://github.com/rust-netlink/netlink-packet-utils) | 0.5.2 | MIT | Authors: Corentin Henry |
| [netlink-sys](https://github.com/rust-netlink/netlink-sys) | 0.8.8 | MIT | Authors: Corentin Henry |
| [new_debug_unreachable](https://github.com/mbrubeck/rust-debug-unreachable) | 1.0.6 | MIT | Copyright (c) 2015 Jonathan Reem |
| [no_std_io2](https://github.com/wcampbell0x2a/no-std-io2) | 0.9.4 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020-2021  Brendan Molloy |
| [nom](https://github.com/Geal/nom) | 7.1.3 | MIT | Copyright (c) 2014-2019 Geoffroy Couprie |
| [notify](https://github.com/notify-rs/notify.git) | 8.2.2 | CC0-1.0 | Authors: Félix Saparelli, Daniel Faust, Aron Heinecke |
| [notify-types](https://github.com/notify-rs/notify.git) | 2.3.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2023 Notify Contributors; Copyright (c) 2023 Notify Contributors |
| [ntapi](https://github.com/MSxDOS/ntapi) | 0.4.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works |
| [nu-ansi-term](https://github.com/nushell/nu-ansi-term) | 0.50.3 | MIT | Copyright (c) 2014 Benjamin Sago; Copyright (c) 2021-2022 The Nushell Project Developers |
| [num-bigint](https://github.com/rust-num/num-bigint) | 0.4.8 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [num-bigint-dig](https://github.com/dignifiedquire/num-bigint) | 0.8.6 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [num-conv](https://github.com/jhpratt/num-conv) | 0.2.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Jacob Pratt |
| [num-integer](https://github.com/rust-num/num-integer) | 0.1.47 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [num-iter](https://github.com/rust-num/num-iter) | 0.1.46 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [num-traits](https://github.com/rust-num/num-traits) | 0.2.19 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [num_enum](https://github.com/illicitonion/num_enum) | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018, Daniel Wagner-Hall |
| [num_enum_derive](https://github.com/illicitonion/num_enum) | 0.7.6 | BSD-3-Clause OR MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018, Daniel Wagner-Hall |
| [num_threads](https://github.com/jhpratt/num_threads) | 0.1.7 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2021 Jacob Pratt; Copyright (c) 2021 Jacob Pratt |
| [oid-registry](https://github.com/rusticata/oid-registry.git) | 0.8.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Pierre Chifflier |
| [once_cell](https://github.com/matklad/once_cell) | 1.21.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [once_cell_polyfill](https://github.com/polyfill-rs/once_cell_polyfill) | 1.70.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [oneshot](https://github.com/faern/oneshot) | 0.1.13 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [opaque-debug](https://github.com/RustCrypto/utils) | 0.3.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2024 The RustCrypto Project Developers |
| [open](https://github.com/Byron/open-rs) | 5.4.3 | MIT | Copyright © `2015` `Sebastian Thiel` |
| [option-ext](https://github.com/soc/option-ext.git) | 0.2.0 | MPL-2.0 | (c) under Patent Claims infringed by Covered Software in the absence of |
| [ordered-float](https://github.com/reem/rust-ordered-float) | 5.5.0 | MIT | Copyright (c) 2015 Jonathan Reem |
| [os_info](https://github.com/stanislav-tkach/os_info) | 3.15.0 | MIT | Copyright (c) 2017 Stanislav Tkach |
| [ownedbytes](https://github.com/quickwit-oss/tantivy) | 0.9.0 | MIT | Authors: Paul Masurel, Pascal Seitz |
| [pack1](https://github.com/Lokathor/pack1) | 1.1.0 | Zlib OR Apache-2.0 OR MIT |  |
| [parking_lot](https://github.com/Amanieu/parking_lot) | 0.12.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 The Rust Project Developers |
| [parking_lot_core](https://github.com/Amanieu/parking_lot) | 0.9.12 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 The Rust Project Developers |
| [paste](https://github.com/dtolnay/paste) | 1.0.15 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [pastey](https://github.com/as1100k/pastey) | 0.2.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [pdf](https://github.com/pdf-rs/pdf) | 0.10.0 | MIT | Authors: Erlend Langseth, Sebastian Köln |
| [pdf_derive](https://github.com/pdf-rs/pdf_derive) | 0.3.0 | MIT | Authors: Erlend Langseth, Sebastian Köln |
| [pem](https://github.com/jcreekmore/pem-rs.git) | 4.0.0 | MIT | Copyright (c) 2016 Jonathan Creekmore |
| [pem-rfc7468](https://github.com/RustCrypto/formats/tree/master/pem-rfc7468) | 0.7.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2021 The RustCrypto Project Developers |
| [pem-rfc7468](https://github.com/RustCrypto/formats) | 1.0.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2021-2025 The RustCrypto Project Developers |
| [percent-encoding](https://github.com/servo/rust-url/) | 2.3.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2013-2025 The rust-url developers |
| [phf](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi |
| [phf_generator](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi |
| [phf_macros](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi |
| [phf_shared](https://github.com/rust-phf/rust-phf) | 0.13.1 | MIT | Copyright (c) 2014-2022 Steven Fackler, Yuki Okushi |
| [pin-project-lite](https://github.com/taiki-e/pin-project-lite) | 0.2.17 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works |
| [pkcs1](https://github.com/RustCrypto/formats/tree/master/pkcs1) | 0.7.5 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2021-2023 The RustCrypto Project Developers |
| [pkcs8](https://github.com/RustCrypto/formats/tree/master/pkcs8) | 0.10.2 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020-2023 The RustCrypto Project Developers |
| [pkcs8](https://github.com/RustCrypto/formats) | 0.11.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020-2026 The RustCrypto Project Developers |
| [plist](https://github.com/ebarnard/rust-plist/) | 1.10.0 | MIT | Copyright (c) 2015 Edward Barnard |
| [png](https://github.com/image-rs/image-png) | 0.17.16 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 nwin |
| [png](https://github.com/image-rs/image-png) | 0.18.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 nwin |
| [polling](https://github.com/smol-rs/polling) | 3.11.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works |
| [polyval](https://github.com/RustCrypto/universal-hashes) | 0.6.2 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019-2023 RustCrypto Developers |
| [potential_utf](https://github.com/unicode-org/icu4x) | 0.1.6 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [powerfmt](https://github.com/jhpratt/powerfmt) | 0.2.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2023 Jacob Pratt et al.; Copyright (c) 2023 Jacob Pratt et al. |
| [ppv-lite86](https://github.com/cryptocorrosion/cryptocorrosion) | 0.2.21 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 The CryptoCorrosion Contributors; Copyright (c) 2019 The CryptoCorrosion Contributors |
| [precomputed-hash](https://github.com/emilio/precomputed-hash) | 0.1.1 | MIT | Copyright (c) 2017 Emilio Cobos Álvarez |
| [prettyplease](https://github.com/dtolnay/prettyplease) | 0.3.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [proc-macro-crate](https://github.com/bkchr/proc-macro-crate) | 3.5.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [proc-macro2](https://github.com/dtolnay/proc-macro2) | 1.0.107 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [prost](https://github.com/tokio-rs/prost) | 0.14.4 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [prost-derive](https://github.com/tokio-rs/prost) | 0.14.4 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [psl](https://github.com/addr-rs/psl) | 2.1.231 | MIT/Apache-2.0 | Copyright (c) 2016 Rushmore Mushambi |
| [psl-types](https://github.com/addr-rs/psl-types) | 2.0.11 | MIT/Apache-2.0 | Copyright (c) 2021 Rushmore Mushambi; (c) You must retain, in the Source form of any Derivative Works |
| [publicsuffix](https://github.com/rushmorem/publicsuffix) | 2.3.0 | MIT/Apache-2.0 | Copyright (c) 2016 Rushmore Mushambi; (c) You must retain, in the Source form of any Derivative Works |
| [pulldown-cmark](https://github.com/raphlinus/pulldown-cmark) | 0.13.6 | MIT | Copyright 2015 Google Inc. All rights reserved. |
| [pulldown-cmark-escape](https://github.com/raphlinus/pulldown-cmark) | 0.11.0 | MIT | Copyright 2015 Google Inc. All rights reserved. |
| [pxfm](https://github.com/awxkee/pxfm) | 0.1.30 | BSD-3-Clause OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2024 Radzivon Bartoshyk; Copyright (c) Radzivon Bartoshyk. All rights reserved. |
| [quick-error](http://github.com/tailhook/quick-error) | 2.0.1 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The quick-error Developers |
| [quick-xml](https://github.com/tafia/quick-xml) | 0.41.0 | MIT | Copyright (c) 2016 Johann Tuffe |
| [quinn](https://github.com/quinn-rs/quinn) | 0.11.11 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018 The quinn Developers |
| [quinn-proto](https://github.com/quinn-rs/quinn) | 0.11.19 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018 The quinn Developers |
| [quinn-udp](https://github.com/quinn-rs/quinn) | 0.5.16 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018 The quinn Developers |
| [quote](https://github.com/dtolnay/quote) | 1.0.47 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [rand](https://github.com/rust-random/rand) | 0.10.2 | MIT OR Apache-2.0 | Copyrights in the Rand project are retained by their contributors. No; (c) You must retain, in the Source form of any Derivative Works; Copyright 2018 Developers of the Rand project; Copyright (c) 2014 The Rust Project Developers |
| [rand](https://github.com/rust-random/rand) | 0.8.8 | MIT OR Apache-2.0 | Copyrights in the Rand project are retained by their contributors. No; (c) You must retain, in the Source form of any Derivative Works; Copyright 2018 Developers of the Rand project; Copyright (c) 2014 The Rust Project Developers |
| [rand](https://github.com/rust-random/rand) | 0.9.5 | MIT OR Apache-2.0 | Copyrights in the Rand project are retained by their contributors. No; (c) You must retain, in the Source form of any Derivative Works; Copyright 2018 Developers of the Rand project; Copyright (c) 2014 The Rust Project Developers |
| [rand_chacha](https://github.com/rust-random/rand) | 0.3.1 | MIT OR Apache-2.0 | Copyrights in the Rand project are retained by their contributors. No; (c) You must retain, in the Source form of any Derivative Works; Copyright 2018 Developers of the Rand project; Copyright (c) 2014 The Rust Project Developers |
| [rand_chacha](https://github.com/rust-random/rand) | 0.9.0 | MIT OR Apache-2.0 | Copyrights in the Rand project are retained by their contributors. No; (c) You must retain, in the Source form of any Derivative Works; Copyright 2018 Developers of the Rand project; Copyright (c) 2014 The Rust Project Developers |
| [rand_core](https://github.com/rust-random/rand_core) | 0.10.1 | MIT OR Apache-2.0 | Copyrights in the Rand project are retained by their contributors. No; (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2026 The Rand Project Developers |
| [rand_core](https://github.com/rust-random/rand) | 0.6.4 | MIT OR Apache-2.0 | Copyrights in the Rand project are retained by their contributors. No; (c) You must retain, in the Source form of any Derivative Works; Copyright 2018 Developers of the Rand project; Copyright (c) 2014 The Rust Project Developers |
| [rand_core](https://github.com/rust-random/rand) | 0.9.5 | MIT OR Apache-2.0 | Copyrights in the Rand project are retained by their contributors. No; (c) You must retain, in the Source form of any Derivative Works; Copyright 2018 Developers of the Rand project; Copyright (c) 2014 The Rust Project Developers |
| [rand_pcg](https://github.com/rust-random/rngs) | 0.10.2 | MIT OR Apache-2.0 | Copyrights in the Rand project are retained by their contributors. No; (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014-2017 Melissa O'Neill and PCG Project contributors; Copyright 2018 Developers of the Rand project |
| [rapidhash](https://github.com/hoxxep/rapidhash) | 4.5.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2024 Liam Gray; Copyright (c) 2024 Liam Gray |
| [rars](https://github.com/bitplane/rars) | 0.13.6 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [raw-window-handle](https://github.com/rust-windowing/raw-window-handle) | 0.6.2 | MIT OR Apache-2.0 OR Zlib | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 Osspial; Copyright (c) 2020 Osspial |
| [rayon](https://github.com/rayon-rs/rayon) | 1.12.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2010 The Rust Project Developers |
| [rayon-core](https://github.com/rayon-rs/rayon) | 1.13.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2010 The Rust Project Developers |
| [rcgen](https://github.com/rustls/rcgen) | 0.14.10 | MIT OR Apache-2.0 | Copyright (c) 2019-2026 est31 and contributors; (c) You must retain, in the Source form of any Derivative Works |
| [read-progress-stream](https://github.com/tmpfs/read-progress-stream) | 1.0.0 | MIT OR Apache-2.0 | Authors: muji |
| [ref-cast](https://github.com/dtolnay/ref-cast) | 1.0.27 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [ref-cast-impl](https://github.com/dtolnay/ref-cast) | 1.0.27 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [regex](https://github.com/rust-lang/regex) | 1.13.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [regex-automata](https://github.com/rust-lang/regex) | 0.4.18 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [regex-syntax](https://github.com/rust-lang/regex) | 0.8.11 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers |
| [reqwest](https://github.com/seanmonstar/reqwest) | 0.12.28 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2016 Sean McArthur; Copyright (c) 2016-2025 Sean McArthur |
| [reqwest](https://github.com/seanmonstar/reqwest) | 0.13.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2016 Sean McArthur; Copyright (c) 2016-2026 Sean McArthur |
| [rfd](https://github.com/PolyMeilex/rfd) | 0.16.0 | MIT | Copyright (c) 2022 Bartłomiej Maryńczak |
| [ring](https://github.com/briansmith/ring) | 0.17.14 | Apache-2.0 AND ISC | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2009 The Go Authors. All rights reserved.; Copyright 2015 The Chromium Authors. All rights reserved.; Copyright 2015-2025 Brian Smith. |
| [rle-decode-fast](https://github.com/WanzenBug/rle-decode-helper) | 1.0.3 | MIT OR Apache-2.0 | Copyright 2019 Moritz "WanzenBug" Wanzenböck |
| [roaring](https://github.com/RoaringBitmap/roaring-rs) | 0.11.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 The roaring-rs developers. |
| [rsa](https://github.com/RustCrypto/RSA) | 0.9.10 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [rusqlite](https://github.com/rusqlite/rusqlite) | 0.44.0 | MIT | Copyright (c) 2014 The rusqlite developers |
| [rust-stemmers](https://github.com/CurrySoftware/rust-stemmers) | 1.2.0 | MIT/BSD-3-Clause | Copyright (c) 2017 Jakob Demler |
| [rustc-hash](https://github.com/rust-lang/rustc-hash) | 2.1.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works |
| [rusticata-macros](https://github.com/rusticata/rusticata-macros.git) | 4.1.0 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Pierre Chifflier |
| [rustix](https://github.com/bytecodealliance/rustix) | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Copyrights in the `rustix` project are retained by their contributors.; (c) You must retain, in the Source form of any Derivative Works |
| [rustls](https://github.com/rustls/rustls) | 0.23.46 | Apache-2.0 OR ISC OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016, Joseph Birr-Pixton; Copyright (c) 2016 Joseph Birr-Pixton |
| [rustls-pki-types](https://github.com/rustls/pki-types) | 1.15.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2023 Dirkjan Ochtman; Copyright (c) 2023 Dirkjan Ochtman |
| [rustls-platform-verifier](https://github.com/rustls/rustls-platform-verifier) | 0.7.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2022 1Password |
| [rustls-platform-verifier-android](https://github.com/rustls/rustls-platform-verifier) | 0.1.1 | MIT OR Apache-2.0 |  |
| [rustls-webpki](https://github.com/rustls/webpki) | 0.103.16 | ISC | Copyright 2015 Brian Smith. |
| [rustversion](https://github.com/dtolnay/rustversion) | 1.0.23 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [ryu](https://github.com/dtolnay/ryu) | 1.0.23 | Apache-2.0 OR BSL-1.0 | (c) You must retain, in the Source form of any Derivative Works |
| [same-file](https://github.com/BurntSushi/same-file) | 1.0.6 | Unlicense/MIT | Copyright (c) 2017 Andrew Gallant |
| [schemars](https://github.com/GREsau/schemars) | 0.8.22 | MIT | Copyright (c) 2019 Graham Esau |
| [schemars](https://github.com/GREsau/schemars) | 0.9.0 | MIT | Copyright (c) 2019 Graham Esau |
| [schemars](https://github.com/GREsau/schemars) | 1.2.2 | MIT | Copyright (c) 2019 Graham Esau |
| [schemars_derive](https://github.com/GREsau/schemars) | 0.8.22 | MIT | Copyright (c) 2019 Graham Esau |
| [scopeguard](https://github.com/bluss/scopeguard) | 1.2.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016-2019 Ulrik Sverdrup "bluss" and scopeguard developers |
| [selectors](https://github.com/servo/stylo) | 0.36.1 | MPL-2.0 | Authors: The Servo Project Developers |
| [selectors](https://github.com/servo/stylo) | 0.38.0 | MPL-2.0 | Authors: The Servo Project Developers |
| [semver](https://github.com/dtolnay/semver) | 1.0.28 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [serde](https://github.com/serde-rs/serde) | 1.0.229 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [serde-untagged](https://github.com/dtolnay/serde-untagged) | 0.1.9 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [serde_core](https://github.com/serde-rs/serde) | 1.0.229 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [serde_derive](https://github.com/serde-rs/serde) | 1.0.229 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [serde_derive_internals](https://github.com/serde-rs/serde) | 0.29.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [serde_json](https://github.com/serde-rs/json) | 1.0.157 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [serde_repr](https://github.com/dtolnay/serde-repr) | 0.1.21 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [serde_spanned](https://github.com/toml-rs/toml) | 1.1.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [serde_urlencoded](https://github.com/nox/serde_urlencoded) | 0.7.1 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Anthony Ramine |
| [serde_with](https://github.com/jonasbb/serde_with/) | 3.22.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 |
| [serde_with_macros](https://github.com/jonasbb/serde_with/) | 3.22.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 |
| [serialize-to-javascript](https://github.com/chippers/serialize-to-javascript) | 0.1.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2021 Chip Reed |
| [serialize-to-javascript-impl](https://github.com/chippers/serialize-to-javascript) | 0.1.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2021 Chip Reed |
| [servo_arc](https://github.com/servo/stylo) | 0.4.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [sha1](https://github.com/RustCrypto/hashes) | 0.10.7 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2006-2009 Graydon Hoare; Copyright (c) 2009-2013 Mozilla Foundation; Copyright (c) 2016 Artyom Pavlov |
| [sha1](https://github.com/RustCrypto/hashes) | 0.11.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016-2026 The RustCrypto Project Developers; Copyright (c) 2016 Artyom Pavlov; Copyright (c) 2009-2013 Mozilla Foundation; Copyright (c) 2006-2009 Graydon Hoare |
| [sha1_smol](https://github.com/mitsuhiko/sha1-smol) | 1.0.1 | BSD-3-Clause | Copyright (c) 2018, the respective contributors, as shown by the AUTHORS file.; Copyright (c) 2006-2009 Graydon Hoare; Copyright (c) 2009-2013 Mozilla Foundation |
| [sha2](https://github.com/RustCrypto/hashes) | 0.10.9 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2006-2009 Graydon Hoare; Copyright (c) 2009-2013 Mozilla Foundation; Copyright (c) 2016 Artyom Pavlov |
| [sha2](https://github.com/RustCrypto/hashes) | 0.11.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016-2026 The RustCrypto Project Developers; Copyright (c) 2016 Artyom Pavlov; Copyright (c) 2009-2013 Mozilla Foundation; Copyright (c) 2006-2009 Graydon Hoare |
| [sharded-slab](https://github.com/hawkw/sharded-slab) | 0.1.7 | MIT | Copyright (c) 2019 Eliza Weisman |
| [signal-hook-registry](https://github.com/vorner/signal-hook) | 1.4.8 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 tokio-jsonrpc developers |
| [signature](https://github.com/RustCrypto/traits/tree/master/signature) | 2.2.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2023 RustCrypto Developers |
| [signature](https://github.com/RustCrypto/traits) | 3.0.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2026 RustCrypto Developers |
| [simd-adler32](https://github.com/mcountryman/simd-adler32) | 0.3.10 | MIT | Copyright (c) [2021] [Marvin Countryman] |
| [simd_cesu8](https://github.com/seancroach/simd_cesu8) | 1.2.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works |
| [simdutf8](https://github.com/rusticstuff/simdutf8) | 0.1.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [simsimd](https://github.com/ashvardanian/SimSIMD) | 6.5.16 | Apache-2.0 | Authors: Ash Vardanian |
| [siphasher](https://github.com/jedisct1/rust-siphash) | 1.0.3 | MIT/Apache-2.0 | Copyright 2012-2016 The Rust Project Developers.; Copyright 2016-2026 Frank Denis. |
| [sketches-ddsketch](https://github.com/mheffner/rust-sketches-ddsketch) | 0.4.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright [2019] [Mike Heffner] |
| [slab](https://github.com/tokio-rs/slab) | 0.4.12 | MIT | Copyright (c) 2019 Carl Lerche |
| [smallvec](https://github.com/servo/rust-smallvec) | 1.16.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018 The Servo Project Developers |
| [snafu](https://github.com/shepmaster/snafu) | 0.8.9 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019- Jake Goulding; Copyright (c) 2019- Jake Goulding |
| [snafu-derive](https://github.com/shepmaster/snafu) | 0.8.9 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019- Jake Goulding; Copyright (c) 2019- Jake Goulding |
| [socket2](https://github.com/rust-lang/socket2) | 0.6.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 Alex Crichton |
| [softaes](https://github.com/jedisct1/rust-softaes) | 0.1.5 | MIT | Copyright (c) 2020-2026 Frank Denis |
| [softbuffer](https://github.com/rust-windowing/softbuffer) | 0.4.8 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2022 Kirill Chibisov |
| [souvlaki](https://github.com/Sinono3/souvlaki) | 0.8.3 | MIT | Copyright (c) 2021 Aldo Acevedo |
| [spin](https://github.com/mvdnes/spin-rs.git) | 0.9.9 | MIT | Copyright (c) 2014 Mathijs van de Nes |
| [spki](https://github.com/RustCrypto/formats/tree/master/spki) | 0.7.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2021-2023 The RustCrypto Project Developers |
| [spki](https://github.com/RustCrypto/formats) | 0.8.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2021-2026 The RustCrypto Project Developers |
| [stable_deref_trait](https://github.com/storyyeller/stable_deref_trait) | 1.2.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Robert Grosse |
| [string_cache](https://github.com/servo/string-cache) | 0.9.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2012-2013 Mozilla Foundation |
| [stringprep](https://github.com/sfackler/rust-stringprep) | 0.1.5 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 The rust-stringprep Developers |
| [strsim](https://github.com/rapidfuzz/strsim-rs) | 0.11.1 | MIT | Copyright (c) 2015 Danny Guo; Copyright (c) 2016 Titus Wormer; Copyright (c) 2018 Akash Kurdekar |
| [strum](https://github.com/Peternator7/strum) | 0.26.3 | MIT | Copyright (c) 2019 Peter Glotfelty |
| [strum_macros](https://github.com/Peternator7/strum) | 0.26.4 | MIT | Copyright (c) 2019 Peter Glotfelty |
| [subtle](https://github.com/dalek-cryptography/subtle) | 2.6.1 | BSD-3-Clause | Copyright (c) 2016-2017 Isis Agora Lovecruft, Henry de Valence. All rights reserved.; Copyright (c) 2016-2024 Isis Agora Lovecruft. All rights reserved. |
| [symlink](https://gitlab.com/chris-morgan/symlink) | 0.1.0 | MIT/Apache-2.0 | Copyright (c) 2014 Chris Morgan and the Teepee project developers; (c) You must retain, in the Source form of any Derivative Works |
| [syn](https://github.com/dtolnay/syn) | 1.0.109 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [syn](https://github.com/dtolnay/syn) | 2.0.119 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [syn](https://github.com/dtolnay/syn) | 3.0.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [sync_wrapper](https://github.com/Actyx/sync_wrapper) | 1.0.2 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [synstructure](https://github.com/mystor/synstructure) | 0.13.2 | MIT | Copyright 2016 Nika Layzell |
| [sys-locale](https://github.com/1Password/sys-locale) | 0.3.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2021 1Password |
| [sysinfo](https://github.com/GuillaumeGomez/sysinfo) | 0.34.2 | MIT | Copyright (c) 2015 Guillaume Gomez |
| [tantivy](https://github.com/quickwit-oss/tantivy) | 0.26.1 | MIT | Copyright (c) 2018 by the project authors, as listed in the AUTHORS file. |
| [tantivy-bitpacker](https://github.com/quickwit-oss/tantivy) | 0.10.0 | MIT | Authors: Paul Masurel |
| [tantivy-columnar](https://github.com/quickwit-oss/tantivy) | 0.7.0 | MIT |  |
| [tantivy-common](https://github.com/quickwit-oss/tantivy) | 0.11.0 | MIT | Authors: Paul Masurel, Pascal Seitz |
| [tantivy-fst](https://github.com/quickwit-inc/fst) | 0.5.0 | Unlicense/MIT | Copyright (c) 2015 Andrew Gallant; Copyright (c) 2019 Paul Masurel |
| [tantivy-query-grammar](https://github.com/quickwit-oss/tantivy) | 0.26.0 | MIT | Authors: Paul Masurel |
| [tantivy-sstable](https://github.com/quickwit-oss/tantivy) | 0.7.0 | MIT |  |
| [tantivy-stacker](https://github.com/quickwit-oss/tantivy) | 0.7.0 | MIT |  |
| [tantivy-tokenizer-api](https://github.com/quickwit-oss/tantivy) | 0.7.0 | MIT |  |
| [tao](https://github.com/tauri-apps/tao) | 0.37.3 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [tao-macros](https://github.com/tauri-apps/tao) | 0.1.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2022 - Present Tauri Apps Contributors |
| [tauri](https://github.com/tauri-apps/tauri) | 2.11.5 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-codegen](https://github.com/tauri-apps/tauri) | 2.6.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-macros](https://github.com/tauri-apps/tauri) | 2.6.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-biometric](https://github.com/tauri-apps/plugins-workspace) | 2.3.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-cli](https://github.com/tauri-apps/plugins-workspace) | 2.4.1 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-clipboard-manager](https://github.com/tauri-apps/plugins-workspace) | 2.3.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-deep-link](https://github.com/tauri-apps/plugins-workspace) | 2.4.10 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-device-info](https://github.com/edisdev/tauri-plugin-device-info) | 1.1.0 | MIT | Copyright (c) 2024 Hatice Edis |
| [tauri-plugin-dialog](https://github.com/tauri-apps/plugins-workspace) | 2.7.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-fs](https://github.com/tauri-apps/plugins-workspace) | 2.5.2 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-haptics](https://github.com/tauri-apps/plugins-workspace) | 2.3.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-http](https://github.com/tauri-apps/plugins-workspace) | 2.6.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-log](https://github.com/tauri-apps/plugins-workspace) | 2.9.1 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-opener](https://github.com/tauri-apps/plugins-workspace) | 2.5.5 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-os](https://github.com/tauri-apps/plugins-workspace) | 2.3.2 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-persisted-scope](https://github.com/tauri-apps/plugins-workspace) | 2.3.8 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-process](https://github.com/tauri-apps/plugins-workspace) | 2.3.1 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-sharekit](https://github.com/Choochmeque/tauri-plugin-sharekit) | 0.3.1 | MIT | Copyright (c) 2025 Vladimir Pankratov |
| [tauri-plugin-single-instance](https://github.com/tauri-apps/plugins-workspace) | 2.4.4 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present The Tauri Programme in the Commons Conservancy |
| tauri-plugin-turso | 0.1.0 | MIT | Authors: Huakun |
| [tauri-plugin-websocket](https://github.com/tauri-apps/plugins-workspace) | 2.4.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-plugin-webview-upgrade](https://github.com/readest/tauri-plugin-webview-upgrade) | 0.1.0 | MIT | Copyright (c) 2026 Readest |
| [tauri-plugin-window-state](https://github.com/tauri-apps/plugins-workspace) | 2.4.1 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-runtime](https://github.com/tauri-apps/tauri) | 2.11.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-runtime-wry](https://github.com/tauri-apps/tauri) | 2.11.4 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tauri-utils](https://github.com/tauri-apps/tauri) | 2.9.3 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [tempfile](https://github.com/Stebalien/tempfile) | 3.27.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 Steven Allen |
| [tendril](https://github.com/servo/html5ever) | 0.5.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 Keegan McAllister |
| [thiserror](https://github.com/dtolnay/thiserror) | 1.0.69 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [thiserror](https://github.com/dtolnay/thiserror) | 2.0.20 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [thiserror-impl](https://github.com/dtolnay/thiserror) | 1.0.69 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [thiserror-impl](https://github.com/dtolnay/thiserror) | 2.0.20 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [thread_local](https://github.com/Amanieu/thread_local-rs) | 1.1.10 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 The Rust Project Developers |
| [tiff](https://github.com/image-rs/image-tiff) | 0.11.3 | MIT | Copyright (c) 2018 PistonDevelopers |
| [time](https://github.com/time-rs/time) | 0.3.55 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Jacob Pratt et al. |
| [time-core](https://github.com/time-rs/time) | 0.1.9 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Jacob Pratt et al. |
| [time-macros](https://github.com/time-rs/time) | 0.2.32 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Jacob Pratt et al. |
| [tinystr](https://github.com/unicode-org/icu4x) | 0.8.4 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [tinyvec](https://github.com/Lokathor/tinyvec) | 1.13.2 | Zlib OR Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 Daniel "Lokathor" Gee. |
| [tinyvec_macros](https://github.com/Soveu/tinyvec_macros) | 0.1.1 | MIT OR Apache-2.0 OR Zlib | (c) You must retain, in the Source form of any Derivative Works; Copyright 2020 Tomasz "Soveu" Marx; Copyright (c) 2020 Soveu; (C) 2020 Tomasz "Soveu" Marx |
| [tokio](https://github.com/tokio-rs/tokio) | 1.55.0 | MIT | Copyright (c) Tokio Contributors |
| [tokio-macros](https://github.com/tokio-rs/tokio) | 2.7.2 | MIT | Copyright (c) 2019 Yoshua Wuyts; Copyright (c) Tokio Contributors |
| [tokio-rustls](https://github.com/rustls/tokio-rustls) | 0.26.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2017 quininer kel; Copyright (c) 2017 quininer kel |
| [tokio-stream](https://github.com/tokio-rs/tokio) | 0.1.19 | MIT | Copyright (c) Tokio Contributors |
| [tokio-tungstenite](https://github.com/snapview/tokio-tungstenite) | 0.29.0 | MIT | Copyright (c) 2017 Daniel Abramov; Copyright (c) 2017 Alexey Galakhov |
| [tokio-util](https://github.com/tokio-rs/tokio) | 0.7.19 | MIT | Copyright (c) Tokio Contributors |
| [toml](https://github.com/toml-rs/toml) | 1.1.5+spec-1.1.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [toml_datetime](https://github.com/toml-rs/toml) | 1.1.1+spec-1.1.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [toml_edit](https://github.com/toml-rs/toml) | 0.25.13+spec-1.1.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [toml_parser](https://github.com/toml-rs/toml) | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [toml_writer](https://github.com/toml-rs/toml) | 1.1.2+spec-1.1.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Individual contributors |
| [tower](https://github.com/tower-rs/tower) | 0.5.3 | MIT | Copyright (c) 2019 Tower Contributors |
| [tower-http](https://github.com/tower-rs/tower-http) | 0.6.11 | MIT | Copyright (c) 2019-2021 Tower Contributors |
| [tower-layer](https://github.com/tower-rs/tower) | 0.3.3 | MIT | Copyright (c) 2019 Tower Contributors |
| [tower-service](https://github.com/tower-rs/tower) | 0.3.3 | MIT | Copyright (c) 2019 Tower Contributors |
| [tracing](https://github.com/tokio-rs/tracing) | 0.1.44 | MIT | Copyright (c) 2019 Tokio Contributors |
| [tracing-appender](https://github.com/tokio-rs/tracing) | 0.2.5 | MIT | Copyright (c) 2019 Tokio Contributors |
| [tracing-attributes](https://github.com/tokio-rs/tracing) | 0.1.31 | MIT | Copyright (c) 2019 Tokio Contributors |
| [tracing-core](https://github.com/tokio-rs/tracing) | 0.1.36 | MIT | Copyright (c) 2019 Tokio Contributors |
| [tracing-log](https://github.com/tokio-rs/tracing) | 0.2.0 | MIT | Copyright (c) 2019 Tokio Contributors |
| [tracing-subscriber](https://github.com/tokio-rs/tracing) | 0.3.23 | MIT | Copyright (c) 2019 Tokio Contributors |
| [tray-icon](https://github.com/tauri-apps/tray-icon) | 0.24.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2022-2022 Tauri Programme within The Commons Conservancy |
| [try-lock](https://github.com/seanmonstar/try-lock) | 0.2.5 | MIT | Copyright (c) 2018-2023 Sean McArthur; Copyright (c) 2016 Alex Crichton |
| [tungstenite](https://github.com/snapview/tungstenite-rs) | 0.29.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Alexey Galakhov; Copyright (c) 2016 Jason Housley |
| [tungstenite](https://github.com/snapview/tungstenite-rs) | 0.30.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Alexey Galakhov; Copyright (c) 2016 Jason Housley |
| [turso](https://github.com/tursodatabase/turso) | 0.6.1 | MIT | Authors: the Turso authors |
| [turso_core](https://github.com/tursodatabase/turso) | 0.6.1 | MIT | Authors: the Turso authors |
| [turso_ext](https://github.com/tursodatabase/turso) | 0.6.1 | MIT | Authors: the Turso authors |
| [turso_macros](https://github.com/tursodatabase/turso) | 0.6.1 | MIT | Authors: the Turso authors |
| [turso_parser](https://github.com/tursodatabase/turso) | 0.6.1 | MIT | Authors: the Turso authors |
| [turso_sdk_kit](https://github.com/tursodatabase/turso) | 0.6.1 | MIT | Authors: the Turso authors |
| [turso_sdk_kit_macros](https://github.com/tursodatabase/turso) | 0.6.1 | MIT | Authors: the Turso authors |
| [turso_sync_engine](https://github.com/tursodatabase/turso) | 0.6.1 | MIT | Authors: the Turso authors |
| [turso_sync_sdk_kit](https://github.com/tursodatabase/turso) | 0.6.1 | MIT | Authors: the Turso authors |
| [twox-hash](https://github.com/shepmaster/twox-hash) | 2.1.4 | MIT | Copyright (c) 2015 Jake Goulding |
| [typed-path](https://github.com/chipsenkbeil/typed-path) | 0.12.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [typeid](https://github.com/dtolnay/typeid) | 1.0.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [typenum](https://github.com/paholg/typenum) | 1.20.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2014 Paho Lurie-Gregg; Copyright (c) 2014 Paho Lurie-Gregg |
| [typetag](https://github.com/dtolnay/typetag) | 0.2.23 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [typetag-impl](https://github.com/dtolnay/typetag) | 0.2.23 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [uncased](https://github.com/SergioBenitez/uncased) | 0.9.10 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020 Sergio Benitez |
| [unic-char-property](https://github.com/open-i18n/rust-unic/) | 0.9.0 | MIT/Apache-2.0 | Authors: The UNIC Project Developers |
| [unic-char-range](https://github.com/open-i18n/rust-unic/) | 0.9.0 | MIT/Apache-2.0 | Authors: The UNIC Project Developers |
| [unic-common](https://github.com/open-i18n/rust-unic/) | 0.9.0 | MIT/Apache-2.0 | Authors: The UNIC Project Developers |
| [unic-ucd-ident](https://github.com/open-i18n/rust-unic/) | 0.9.0 | MIT/Apache-2.0 | Authors: The UNIC Project Developers |
| [unic-ucd-version](https://github.com/open-i18n/rust-unic/) | 0.9.0 | MIT/Apache-2.0 | Authors: The UNIC Project Developers |
| [unicase](https://github.com/seanmonstar/unicase) | 2.10.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014-2026 Sean McArthur |
| [unicode-bidi](https://github.com/servo/unicode-bidi) | 0.3.18 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The Rust Project Developers |
| [unicode-ident](https://github.com/dtolnay/unicode-ident) | 1.0.24 | (MIT OR Apache-2.0) AND Unicode-3.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright © 1991-2023 Unicode, Inc. |
| [unicode-normalization](https://github.com/unicode-rs/unicode-normalization) | 0.1.25 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The Rust Project Developers |
| [unicode-properties](https://github.com/unicode-rs/unicode-properties) | 0.1.4 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The Rust Project Developers |
| [unicode-segmentation](https://github.com/unicode-rs/unicode-segmentation) | 1.13.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The Rust Project Developers |
| [unicode-width](https://github.com/unicode-rs/unicode-width) | 0.1.14 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The Rust Project Developers |
| [universal-hash](https://github.com/RustCrypto/traits) | 0.5.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019-2020 RustCrypto Developers |
| [untrusted](https://github.com/briansmith/untrusted) | 0.9.0 | ISC | Copyright 2015-2016 Brian Smith. |
| [uom](https://github.com/iliekturtles/uom) | 0.30.0 | Apache-2.0/MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019 Mike Boutin |
| [url](https://github.com/servo/rust-url) | 2.5.9 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2013-2025 The rust-url developers |
| [urlpattern](https://github.com/denoland/rust-urlpattern) | 0.3.0 | MIT | Copyright (c) 2021 the Deno authors |
| [urlpattern](https://github.com/denoland/rust-urlpattern) | 0.6.0 | MIT | Copyright (c) 2021 the Deno authors |
| [utf8-ranges](https://github.com/BurntSushi/utf8-ranges) | 1.0.5 | Unlicense/MIT | Copyright (c) 2015 Andrew Gallant |
| [utf8_iter](https://github.com/hsivonen/utf8_iter) | 1.0.4 | Apache-2.0 OR MIT | Copyright Mozilla Foundation; (c) You must retain, in the Source form of any Derivative Works |
| [utf8parse](https://github.com/alacritty/vte) | 0.2.2 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Joe Wilm |
| [uuid](https://github.com/uuid-rs/uuid) | 1.26.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The Rust Project Developers; Copyright (c) 2018 Ashley Mannix, Christopher Armstrong, Dylan DPC, Hunar Roop Kahlon |
| [walkdir](https://github.com/BurntSushi/walkdir) | 2.5.0 | Unlicense/MIT | Copyright (c) 2015 Andrew Gallant |
| [want](https://github.com/seanmonstar/want) | 0.3.1 | MIT | Copyright (c) 2018-2019 Sean McArthur |
| [web-time](https://github.com/daxpedda/web-time) | 1.1.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2023 dAxpeDDa; Copyright (c) 2023 dAxpeDDa |
| [web_atoms](https://github.com/servo/html5ever) | 0.2.6 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2014 The html5ever Project Developers |
| [webpki-roots](https://github.com/rustls/webpki-roots) | 0.26.11 | CDLA-Permissive-2.0 |  |
| [webpki-roots](https://github.com/rustls/webpki-roots) | 1.0.10 | CDLA-Permissive-2.0 |  |
| [webview2-com](https://github.com/wravery/webview2-rs) | 0.38.2 | MIT |  |
| [webview2-com-macros](https://github.com/wravery/webview2-rs) | 0.8.1 | MIT |  |
| [webview2-com-sys](https://github.com/wravery/webview2-rs) | 0.38.2 | MIT |  |
| [weezl](https://github.com/image-rs/weezl) | 0.1.12 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) HeroicKatora 2020 |
| [wide](https://github.com/Lokathor/wide) | 1.8.0 | Zlib OR Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright 2020 Daniel "Lokathor" Gee; Copyright (c) 2020 Daniel "Lokathor" Gee; Copyright (c) 2020 Daniel "Lokathor" Gee. |
| [winapi](https://github.com/retep998/winapi-rs) | 0.3.9 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015-2018 The winapi-rs Developers |
| [winapi-util](https://github.com/BurntSushi/winapi-util) | 0.1.11 | Unlicense OR MIT | Copyright (c) 2017 Andrew Gallant |
| [window-vibrancy](https://github.com/tauri-apps/tauri-plugin-vibrancy) | 0.6.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020-2022 Tauri Programme within The Commons Conservancy |
| [windows](https://github.com/microsoft/windows-rs) | 0.44.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows](https://github.com/microsoft/windows-rs) | 0.48.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows](https://github.com/microsoft/windows-rs) | 0.57.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows](https://github.com/microsoft/windows-rs) | 0.58.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows](https://github.com/microsoft/windows-rs) | 0.61.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows](https://github.com/microsoft/windows-rs) | 0.62.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-collections](https://github.com/microsoft/windows-rs) | 0.2.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-collections](https://github.com/microsoft/windows-rs) | 0.3.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-core](https://github.com/microsoft/windows-rs) | 0.57.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-core](https://github.com/microsoft/windows-rs) | 0.58.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-core](https://github.com/microsoft/windows-rs) | 0.61.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-core](https://github.com/microsoft/windows-rs) | 0.62.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-future](https://github.com/microsoft/windows-rs) | 0.2.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-future](https://github.com/microsoft/windows-rs) | 0.3.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-implement](https://github.com/microsoft/windows-rs) | 0.57.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-implement](https://github.com/microsoft/windows-rs) | 0.58.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-implement](https://github.com/microsoft/windows-rs) | 0.60.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-interface](https://github.com/microsoft/windows-rs) | 0.57.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-interface](https://github.com/microsoft/windows-rs) | 0.58.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-interface](https://github.com/microsoft/windows-rs) | 0.59.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-link](https://github.com/microsoft/windows-rs) | 0.1.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-link](https://github.com/microsoft/windows-rs) | 0.101.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-link](https://github.com/microsoft/windows-rs) | 0.2.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-native-keyring-store](https://github.com/open-source-cooperative/windows-native-keyring-store.git) | 1.1.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright [2017] [keyring developers]; Copyright (c) 2016 keyring Developers |
| [windows-numerics](https://github.com/microsoft/windows-rs) | 0.2.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-numerics](https://github.com/microsoft/windows-rs) | 0.3.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-registry](https://github.com/microsoft/windows-rs) | 0.5.3 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-registry](https://github.com/microsoft/windows-rs) | 0.6.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-result](https://github.com/microsoft/windows-rs) | 0.1.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-result](https://github.com/microsoft/windows-rs) | 0.2.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-result](https://github.com/microsoft/windows-rs) | 0.3.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-result](https://github.com/microsoft/windows-rs) | 0.4.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-strings](https://github.com/microsoft/windows-rs) | 0.1.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-strings](https://github.com/microsoft/windows-rs) | 0.4.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-strings](https://github.com/microsoft/windows-rs) | 0.5.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.48.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.59.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.60.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-sys](https://github.com/microsoft/windows-rs) | 0.61.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-targets](https://github.com/microsoft/windows-rs) | 0.42.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-targets](https://github.com/microsoft/windows-rs) | 0.48.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-targets](https://github.com/microsoft/windows-rs) | 0.52.6 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-targets](https://github.com/microsoft/windows-rs) | 0.53.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-threading](https://github.com/microsoft/windows-rs) | 0.1.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-threading](https://github.com/microsoft/windows-rs) | 0.2.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows-version](https://github.com/microsoft/windows-rs) | 0.1.7 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows_x86_64_msvc](https://github.com/microsoft/windows-rs) | 0.42.2 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows_x86_64_msvc](https://github.com/microsoft/windows-rs) | 0.48.5 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows_x86_64_msvc](https://github.com/microsoft/windows-rs) | 0.52.6 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [windows_x86_64_msvc](https://github.com/microsoft/windows-rs) | 0.53.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation. |
| [winnow](https://github.com/winnow-rs/winnow) | 1.0.4 | MIT |  |
| [winreg](https://github.com/gentoo90/winreg-rs) | 0.52.0 | MIT | Copyright (c) 2015 Igor Shaula |
| [wio](https://github.com/retep998/wio-rs) | 0.2.2 | MIT/Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2015 The winapi-rs Developers |
| [wmi](https://github.com/ohadravid/wmi-rs) | 0.13.4 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [writeable](https://github.com/unicode-org/icu4x) | 0.6.4 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [wry](https://github.com/tauri-apps/wry) | 0.56.1 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2020-2023 Ngo Iok Ui & Tauri Programme within The Commons Conservancy |
| [x509-parser](https://github.com/rusticata/x509-parser.git) | 0.18.1 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 Pierre Chifflier |
| [yasna](https://github.com/qnighy/yasna.rs) | 0.6.0 | MIT OR Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2016 Masaki Hara |
| [yoke](https://github.com/unicode-org/icu4x) | 0.8.3 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [yoke-derive](https://github.com/unicode-org/icu4x) | 0.8.2 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [zerocopy](https://github.com/google/zerocopy) | 0.8.56 | BSD-2-Clause OR Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright 2023 The Fuchsia Authors; Copyright 2019 The Fuchsia Authors. |
| [zerocopy-derive](https://github.com/google/zerocopy) | 0.8.56 | BSD-2-Clause OR Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright 2023 The Fuchsia Authors; Copyright 2019 The Fuchsia Authors. |
| [zerofrom](https://github.com/unicode-org/icu4x) | 0.1.8 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [zerofrom-derive](https://github.com/unicode-org/icu4x) | 0.1.7 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [zeroize](https://github.com/RustCrypto/utils) | 1.9.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2018-2026 The RustCrypto Project Developers |
| [zeroize_derive](https://github.com/RustCrypto/utils) | 1.5.0 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2019-2026 The RustCrypto Project Developers |
| [zerotrie](https://github.com/unicode-org/icu4x) | 0.2.5 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [zerovec](https://github.com/unicode-org/icu4x) | 0.11.8 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [zerovec-derive](https://github.com/unicode-org/icu4x) | 0.11.6 | Unicode-3.0 | Copyright © 2020-2024 Unicode, Inc. |
| [zip](https://github.com/zip-rs/zip2) | 9.0.5 | MIT | Copyright (c) 2014 Mathijs van de Nes |
| [zlib-rs](https://github.com/trifectatechfoundation/zlib-rs) | 0.6.7 | Zlib | (C) 2024 Trifecta Tech Foundation |
| [zmij](https://github.com/dtolnay/zmij) | 1.0.23 | MIT | Authors: David Tolnay |
| [zopfli](https://github.com/zopfli-rs/zopfli) | 0.8.3 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2011 Google Inc. |
| [zstd](https://github.com/gyscos/zstd-rs) | 0.13.6 | BSD-3-Clause | Copyright (c) 2026, Alexandre Bury |
| [zstd-safe](https://github.com/gyscos/zstd-rs) | 7.4.2 | BSD-3-Clause | Copyright (c) 2026, Alexandre Bury |
| [zstd-sys](https://github.com/gyscos/zstd-rs) | 2.2.1+zstd.1.6.0 | BSD-3-Clause AND BSD-2-Clause | Copyright (c) 2026, Alexandre Bury; Copyright (C) 2013-2016, Yann Collet.; Copyright (c) Meta Platforms, Inc. and affiliates. All rights reserved. |
| [zune-core](https://github.com/etemesi254/zune-image) | 0.5.3 | MIT OR Apache-2.0 OR Zlib | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) zune-image developers |
| [zune-jpeg](https://github.com/etemesi254/zune-image/tree/dev/crates/zune-jpeg) | 0.5.15 | MIT OR Apache-2.0 OR Zlib | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) zune-image developers |

## JavaScript packages (991)

Everything that the package list of the app asks for. Many of them only help to build the app and are not inside it. Exact versions: `pnpm-lock.yaml`.

| Package | Version | Licence | Copyright |
|---|---|---|---|
| [@ai-sdk/gateway](https://ai-sdk.dev/docs) | 3.0.208 | Apache-2.0 | Copyright 2023 Vercel, Inc. |
| [@ai-sdk/openai-compatible](https://ai-sdk.dev/docs) | 2.0.81 | Apache-2.0 | Copyright 2023 Vercel, Inc. |
| [@ai-sdk/provider](https://ai-sdk.dev/docs) | 3.0.18 | Apache-2.0 | Copyright 2023 Vercel, Inc. |
| [@ai-sdk/provider-utils](https://ai-sdk.dev/docs) | 4.0.57 | Apache-2.0 |  |
| [@ai-sdk/react](https://ai-sdk.dev/docs) | 3.0.302 | Apache-2.0 | Copyright 2023 Vercel, Inc. |
| [@antfu/install-pkg](https://github.com/antfu/install-pkg#readme) | 1.1.0 | MIT | Copyright (c) 2021 Anthony Fu &lt;https://github.com/antfu> |
| [@assistant-ui/react](https://www.assistant-ui.com/) | 0.11.58 | MIT | Copyright (c) 2025 AgentbaseAI Inc. |
| [@assistant-ui/react-ai-sdk](https://www.assistant-ui.com/) | 1.2.0 | MIT | Copyright (c) 2025 AgentbaseAI Inc. |
| [@assistant-ui/react-markdown](https://www.assistant-ui.com/) | 0.11.9 | MIT | Copyright (c) 2025 AgentbaseAI Inc. |
| [@assistant-ui/tap](https://www.assistant-ui.com/) | 0.3.6 | MIT | Copyright (c) 2025 AgentbaseAI Inc. |
| [@ast-grep/napi](https://ast-grep.github.io) | 0.45.3 | MIT | Copyright (c) 2020 N-API for Rust |
| [@ast-grep/napi-win32-x64-msvc](https://github.com/ast-grep/ast-grep#readme) | 0.45.3 | MIT |  |
| [@aws-crypto/crc32](https://github.com/aws/aws-sdk-js-crypto-helpers/tree/master/packages/crc32) | 5.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@aws-crypto/crc32c](https://github.com/aws/aws-sdk-js-crypto-helpers/tree/master/packages/crc32c) | 5.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@aws-crypto/sha1-browser](https://github.com/aws/aws-sdk-js-crypto-helpers/tree/master/packages/sha1-browser) | 5.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@aws-crypto/sha256-browser](https://github.com/aws/aws-sdk-js-crypto-helpers/tree/master/packages/sha256-browser) | 5.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@aws-crypto/sha256-js](https://github.com/aws/aws-sdk-js-crypto-helpers/tree/master/packages/sha256-js) | 5.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@aws-crypto/supports-web-crypto](https://github.com/aws/aws-sdk-js-crypto-helpers/tree/master/packages/supports-web-crypto) | 5.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@aws-crypto/util](https://github.com/aws/aws-sdk-js-crypto-helpers/tree/master/packages/util) | 5.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@aws-sdk/client-cloudfront](https://github.com/aws/aws-sdk-js-v3/tree/main/clients/client-cloudfront) | 3.984.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/client-dynamodb](https://github.com/aws/aws-sdk-js-v3/tree/main/clients/client-dynamodb) | 3.984.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/client-lambda](https://github.com/aws/aws-sdk-js-v3/tree/main/clients/client-lambda) | 3.984.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/client-s3](https://github.com/aws/aws-sdk-js-v3/tree/main/clients/client-s3) | 3.1045.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/client-s3](https://github.com/aws/aws-sdk-js-v3/tree/main/clients/client-s3) | 3.984.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/client-sqs](https://github.com/aws/aws-sdk-js-v3/tree/main/clients/client-sqs) | 3.984.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/core](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/core) | 3.974.8 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/crc64-nvme](https://github.com/aws/aws-sdk-js-v3/tree/main/packages/crc64-nvme) | 3.972.7 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/credential-provider-env](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/credential-provider-env) | 3.972.34 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/credential-provider-http](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/credential-provider-http) | 3.972.36 | Apache-2.0 | Author: AWS SDK for JavaScript Team |
| [@aws-sdk/credential-provider-ini](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/credential-provider-ini) | 3.972.38 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/credential-provider-login](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/credential-provider-login) | 3.972.38 | Apache-2.0 | Author: AWS SDK for JavaScript Team |
| [@aws-sdk/credential-provider-node](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/credential-provider-node) | 3.972.39 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/credential-provider-process](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/credential-provider-process) | 3.972.34 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/credential-provider-sso](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/credential-provider-sso) | 3.972.38 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/credential-provider-web-identity](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/credential-provider-web-identity) | 3.972.38 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/dynamodb-codec](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/dynamodb-codec) | 3.973.8 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/endpoint-cache](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/endpoint-cache) | 3.972.5 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-bucket-endpoint](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-bucket-endpoint) | 3.972.10 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-endpoint-discovery](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-endpoint-discovery) | 3.972.11 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-expect-continue](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-expect-continue) | 3.972.10 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-flexible-checksums](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-flexible-checksums) | 3.974.16 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2022 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-host-header](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-host-header) | 3.972.10 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-location-constraint](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-location-constraint) | 3.972.10 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-logger](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-logger) | 3.972.10 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-recursion-detection](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-recursion-detection) | 3.972.11 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-sdk-s3](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-sdk-s3) | 3.972.37 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-sdk-sqs](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-sdk-sqs) | 3.972.22 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-ssec](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-ssec) | 3.972.10 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/middleware-user-agent](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/middleware-user-agent) | 3.972.38 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/nested-clients](https://github.com/aws/aws-sdk-js-v3/tree/main/packages/nested-clients) | 3.997.6 | Apache-2.0 | Author: AWS SDK for JavaScript Team |
| [@aws-sdk/region-config-resolver](https://github.com/awslabs/smithy-typescript/tree/main/packages-internal/region-config-resolver) | 3.972.13 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/s3-request-presigner](https://github.com/aws/aws-sdk-js-v3/tree/main/packages/s3-request-presigner) | 3.1045.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/signature-v4-multi-region](https://github.com/aws/aws-sdk-js-v3/tree/main/packages/signature-v4-multi-region) | 3.984.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/signature-v4-multi-region](https://github.com/aws/aws-sdk-js-v3/tree/main/packages/signature-v4-multi-region) | 3.996.25 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/token-providers](https://github.com/aws/aws-sdk-js-v3/tree/main/packages/token-providers) | 3.1041.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/types](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/types) | 3.973.8 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/util-arn-parser](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/util-arn-parser) | 3.972.3 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/util-endpoints](https://github.com/aws/aws-sdk-js-v3/tree/main/packages/util-endpoints) | 3.984.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/util-endpoints](https://github.com/aws/aws-sdk-js-v3/tree/main/packages/util-endpoints) | 3.996.8 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/util-format-url](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/util-format-url) | 3.972.10 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/util-locate-window](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/util-locate-window) | 3.965.5 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/util-user-agent-browser](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/util-user-agent-browser) | 3.972.10 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/util-user-agent-node](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/util-user-agent-node) | 3.973.24 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws-sdk/xml-builder](https://github.com/aws/aws-sdk-js-v3/tree/main/packages-internal/xml-builder) | 3.972.22 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@aws/lambda-invoke-store](https://github.com/awslabs/aws-lambda-invoke-store) | 0.2.4 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@babel/code-frame](https://babel.dev/docs/en/next/babel-code-frame) | 7.29.0 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/code-frame](https://babel.dev/docs/en/next/babel-code-frame) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/compat-data](https://github.com/babel/babel#readme) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/core](https://babel.dev/docs/en/next/babel-core) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/generator](https://babel.dev/docs/en/next/babel-generator) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/helper-compilation-targets](https://github.com/babel/babel#readme) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/helper-globals](https://github.com/babel/babel#readme) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/helper-module-imports](https://babel.dev/docs/en/next/babel-helper-module-imports) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/helper-module-transforms](https://babel.dev/docs/en/next/babel-helper-module-transforms) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/helper-string-parser](https://babel.dev/docs/en/next/babel-helper-string-parser) | 7.27.1 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/helper-string-parser](https://babel.dev/docs/en/next/babel-helper-string-parser) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/helper-validator-identifier](https://github.com/babel/babel#readme) | 7.28.5 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/helper-validator-identifier](https://github.com/babel/babel#readme) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/helper-validator-option](https://github.com/babel/babel#readme) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/helpers](https://babel.dev/docs/en/next/babel-helpers) | 7.29.2 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors; Copyright (c) 2014-present, Facebook, Inc. (ONLY ./src/helpers/regenerator* files) |
| [@babel/parser](https://babel.dev/docs/en/next/babel-parser) | 7.29.7 | MIT | Copyright (C) 2012-2014 by various contributors (see AUTHORS) |
| [@babel/runtime](https://babel.dev/docs/en/next/babel-runtime) | 7.29.2 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/template](https://babel.dev/docs/en/next/babel-template) | 7.28.6 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/template](https://babel.dev/docs/en/next/babel-template) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/traverse](https://babel.dev/docs/en/next/babel-traverse) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/types](https://babel.dev/docs/en/next/babel-types) | 7.29.0 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@babel/types](https://babel.dev/docs/en/next/babel-types) | 7.29.7 | MIT | Copyright (c) 2014-present Sebastian McKenzie and other contributors |
| [@borewit/text-codec](https://github.com/Borewit/text-codec#readme) | 0.2.2 | MIT | Copyright © 2025 Borewit |
| [@braintree/sanitize-url](https://github.com/braintree/sanitize-url#readme) | 7.1.2 | MIT | Copyright (c) 2017 Braintree |
| [@chevrotain/types](https://chevrotain.io/documentation/) | 11.1.2 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@choochmeque/tauri-plugin-sharekit-api](https://github.com/Choochmeque/tauri-plugin-sharekit#readme) | 0.3.1 | MIT | Copyright (c) 2025 Vladimir Pankratov |
| [@cloudflare/kv-asset-handler](https://github.com/cloudflare/workers-sdk#readme) | 0.5.0 | MIT OR Apache-2.0 | Author: |
| [@cloudflare/unenv-preset](https://github.com/cloudflare/workers-sdk#readme) | 2.16.1 | MIT OR Apache-2.0 |  |
| [@cloudflare/workerd-windows-64](https://github.com/cloudflare/workerd#readme) | 1.20260507.1 | Apache-2.0 |  |
| [@cloudflare/workers-types](https://github.com/cloudflare/workerd#readme) | 4.20260518.1 | MIT OR Apache-2.0 | Author: Cloudflare Workers DevProd Team |
| [@cspotcode/source-map-support](https://github.com/cspotcode/node-source-map-support#readme) | 0.8.1 | MIT | Copyright (c) 2014 Evan Wallace |
| [@dnd-kit/accessibility](https://github.com/clauderic/dnd-kit#readme) | 3.1.1 | MIT | Copyright (c) 2021, Claudéric Demers |
| [@dnd-kit/core](https://github.com/clauderic/dnd-kit#readme) | 6.3.1 | MIT | Copyright (c) 2021, Claudéric Demers |
| [@dnd-kit/sortable](https://github.com/clauderic/dnd-kit#readme) | 10.0.0 | MIT | Copyright (c) 2021, Claudéric Demers |
| [@dnd-kit/utilities](https://github.com/clauderic/dnd-kit#readme) | 3.2.2 | MIT | Copyright (c) 2021, Claudéric Demers |
| [@dotenvx/dotenvx](https://github.com/dotenvx/dotenvx) | 2.38.2 | BSD-3-Clause | Copyright (c) 2024, Scott Motte |
| [@dotenvx/primitives](https://github.com/dotenvx/dotenvx) | 3.3.1 | BSD-3-Clause | Copyright (c) 2024, Scott Motte |
| @dotenvx/providers | 0.3.11 | BSD-3-Clause | Copyright (c) 2024, Scott Motte |
| [@dotenvx/tooling](https://github.com/dotenvx/dotenvx) | 1.0.6 | BSD-3-Clause | Copyright (c) 2026, Scott Motte |
| [@emnapi/core](https://github.com/toyobayashi/emnapi#readme) | 1.8.1 | MIT | Copyright (c) 2021-present Toyobayashi |
| [@emnapi/runtime](https://github.com/toyobayashi/emnapi#readme) | 1.8.1 | MIT | Copyright (c) 2021-present Toyobayashi |
| [@emnapi/wasi-threads](https://github.com/toyobayashi/emnapi#readme) | 1.1.0 | MIT | Copyright (c) 2021-present Toyobayashi |
| [@esbuild/win32-x64](https://github.com/evanw/esbuild#readme) | 0.28.1 | MIT |  |
| [@fabianlars/tauri-plugin-oauth](https://github.com/FabianLars/tauri-plugin-oauth#readme) | 2.0.0 | MIT OR Apache-2.0 |  |
| [@floating-ui/core](https://floating-ui.com) | 1.7.5 | MIT | Copyright (c) 2021-present Floating UI contributors |
| [@floating-ui/dom](https://floating-ui.com) | 1.7.6 | MIT | Copyright (c) 2021-present Floating UI contributors |
| [@floating-ui/react-dom](https://floating-ui.com/docs/react-dom) | 2.1.8 | MIT | Copyright (c) 2021-present Floating UI contributors |
| [@floating-ui/utils](https://floating-ui.com) | 0.2.11 | MIT | Copyright (c) 2021-present Floating UI contributors |
| [@googleapis/androidpublisher](https://github.com/googleapis/google-api-nodejs-client) | 36.0.0 | Apache-2.0 | Author: Google LLC |
| [@iconify/types](https://github.com/iconify/iconify) | 2.0.0 | MIT | Copyright (c) 2021 - 2022 Vjacheslav Trushkin / Iconify OÜ |
| [@iconify/utils](https://iconify.design/docs/libraries/utils/) | 3.1.3 | MIT | Copyright (c) 2021-PRESENT Vjacheslav Trushkin |
| [@img/colour](https://github.com/lovell/colour#readme) | 1.1.0 | MIT | Copyright (c) 2012 Heather Arthur; Copyright (c) 2011-2016 Heather Arthur.; Copyright (c) 2016-2021 Josh Junon.; Copyright (c) 2011 Heather Arthur; Copyright (c) 2015 Dmitry Ivanov |
| [@img/sharp-win32-x64](https://sharp.pixelplumbing.com) | 0.35.5 | Apache-2.0 AND LGPL-3.0-or-later | Author: Lovell Fuller |
| @isaacs/nonrecursive-glob-match | 1.0.3 | BlueOak-1.0.0 |  |
| [@jridgewell/gen-mapping](https://github.com/jridgewell/sourcemaps/tree/main/packages/gen-mapping) | 0.3.13 | MIT | Copyright 2024 Justin Ridgewell |
| [@jridgewell/remapping](https://github.com/jridgewell/sourcemaps/tree/main/packages/remapping) | 2.3.5 | MIT | Copyright 2024 Justin Ridgewell |
| [@jridgewell/resolve-uri](https://github.com/jridgewell/resolve-uri#readme) | 3.1.2 | MIT | Copyright 2019 Justin Ridgewell |
| [@jridgewell/source-map](https://github.com/jridgewell/sourcemaps/tree/main/packages/source-map) | 0.3.11 | MIT | Copyright 2024 Justin Ridgewell |
| [@jridgewell/sourcemap-codec](https://github.com/jridgewell/sourcemaps/tree/main/packages/sourcemap-codec) | 1.5.5 | MIT | Copyright 2024 Justin Ridgewell |
| [@jridgewell/trace-mapping](https://github.com/jridgewell/sourcemaps/tree/main/packages/trace-mapping) | 0.3.31 | MIT | Copyright 2024 Justin Ridgewell |
| [@jridgewell/trace-mapping](https://github.com/jridgewell/sourcemaps/tree/main/packages/trace-mapping) | 0.3.9 | MIT | Copyright 2022 Justin Ridgewell |
| [@mermaid-js/parser](https://github.com/mermaid-js/mermaid/tree/develop/packages/mermaid/parser/#readme) | 1.2.0 | MIT | Copyright (c) 2023 Yokozuna59 |
| [@mozilla/readability](https://github.com/mozilla/readability) | 0.6.0 | Apache-2.0 | Copyright (c) 2010 Arc90 Inc |
| [@napi-rs/wasm-runtime](https://napi.rs/) | 1.0.7 | MIT | Author: LongYinan |
| [@napi-rs/wasm-runtime](https://napi.rs/) | 1.1.4 | MIT | Author: LongYinan |
| [@next/env](https://github.com/vercel/next.js#readme) | 16.4.6 | MIT | Author: Next.js Team |
| [@next/swc-win32-x64-msvc](https://github.com/vercel/next.js#readme) | 16.4.6 | MIT |  |
| [@noble/hashes](https://paulmillr.com/noble/) | 1.8.0 | MIT | Copyright (c) 2022 Paul Miller (https://paulmillr.com) |
| [@nodable/entities](https://github.com/nodable/val-parsers#readme) | 2.1.0 | MIT | Author: Amit Gupta |
| [@nodable/entities](https://github.com/nodable/val-parsers#readme) | 3.1.0 | MIT | Author: Amit Gupta |
| [@node-minify/core](https://github.com/srod/node-minify/tree/master/packages/core#readme) | 9.0.2 | MIT | Copyright (c) 2024 Rodolphe Stoclin |
| [@node-minify/terser](https://github.com/srod/node-minify/tree/master/packages/terser#readme) | 9.0.1 | MIT | Copyright (c) 2024 Rodolphe Stoclin |
| [@node-minify/utils](https://github.com/srod/node-minify/tree/master/packages/utils#readme) | 9.0.1 | MIT | Copyright (c) 2024 Rodolphe Stoclin |
| [@opennextjs/aws](https://opennext.js.org/aws) | 4.1.12 | MIT | Copyright (c) 2022 SST |
| [@opennextjs/cloudflare](https://github.com/opennextjs/opennextjs-cloudflare) | 1.20.13 | MIT | Copyright (c) 2020 Cloudflare, Inc. |
| [@opentelemetry/api](https://github.com/open-telemetry/opentelemetry-js/tree/main/api) | 1.9.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@opentelemetry/api-logs](https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/api-logs) | 0.208.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@opentelemetry/core](https://github.com/open-telemetry/opentelemetry-js/tree/main/packages/opentelemetry-core) | 2.8.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@opentelemetry/exporter-logs-otlp-http](https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/exporter-logs-otlp-http) | 0.208.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@opentelemetry/otlp-exporter-base](https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/otlp-exporter-base) | 0.208.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@opentelemetry/otlp-transformer](https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/otlp-transformer) | 0.208.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@opentelemetry/resources](https://github.com/open-telemetry/opentelemetry-js/tree/main/packages/opentelemetry-resources) | 2.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@opentelemetry/resources](https://github.com/open-telemetry/opentelemetry-js/tree/main/packages/opentelemetry-resources) | 2.7.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@opentelemetry/sdk-logs](https://github.com/open-telemetry/opentelemetry-js/tree/main/experimental/packages/sdk-logs) | 0.208.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@opentelemetry/sdk-metrics](https://github.com/open-telemetry/opentelemetry-js/tree/main/packages/sdk-metrics) | 2.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@opentelemetry/sdk-trace-base](https://github.com/open-telemetry/opentelemetry-js/tree/main/packages/opentelemetry-sdk-trace-base) | 2.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@opentelemetry/semantic-conventions](https://github.com/open-telemetry/opentelemetry-js/tree/main/semantic-conventions) | 1.40.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@playwright/test](https://playwright.dev) | 1.60.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation |
| [@poppinss/colors](https://github.com/poppinss/colors#readme) | 4.1.6 | MIT | Copyright 2021 Harminder Virk, contributors |
| [@poppinss/dumper](https://github.com/poppinss/dumper#readme) | 0.6.5 | MIT | Copyright (c) 2023 |
| [@poppinss/exception](https://github.com/poppinss/exception#readme) | 1.2.3 | MIT | Copyright (c) 2023 |
| [@posthog/core](https://github.com/PostHog/posthog-js#readme) | 1.28.7 | MIT |  |
| [@posthog/types](https://github.com/PostHog/posthog-js#readme) | 1.373.2 | MIT | Copyright 2020 Posthog / Hiberly, Inc.; Copyright 2015 Mixpanel, Inc.; (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2012 Functional Software, Inc. dba Sentry; Copyright (c) Meta Platforms, Inc. and affiliates.; Copyright (c) 2015-present 650 Industries, Inc. (aka Expo) |
| [@protobufjs/aspromise](https://github.com/dcodeIO/protobuf.js#readme) | 1.1.2 | BSD-3-Clause | Copyright (c) 2016, Daniel Wirtz  All rights reserved. |
| [@protobufjs/base64](https://github.com/dcodeIO/protobuf.js#readme) | 1.1.2 | BSD-3-Clause | Copyright (c) 2016, Daniel Wirtz  All rights reserved. |
| [@protobufjs/codegen](https://github.com/dcodeIO/protobuf.js#readme) | 2.0.5 | BSD-3-Clause | Copyright (c) 2016, Daniel Wirtz  All rights reserved. |
| [@protobufjs/eventemitter](https://github.com/dcodeIO/protobuf.js#readme) | 1.1.1 | BSD-3-Clause | Copyright (c) 2016, Daniel Wirtz  All rights reserved. |
| [@protobufjs/fetch](https://github.com/dcodeIO/protobuf.js#readme) | 1.1.1 | BSD-3-Clause | Copyright (c) 2016, Daniel Wirtz  All rights reserved. |
| [@protobufjs/float](https://github.com/dcodeIO/protobuf.js#readme) | 1.0.2 | BSD-3-Clause | Copyright (c) 2016, Daniel Wirtz  All rights reserved. |
| [@protobufjs/path](https://github.com/dcodeIO/protobuf.js#readme) | 1.1.2 | BSD-3-Clause | Copyright (c) 2016, Daniel Wirtz  All rights reserved. |
| [@protobufjs/pool](https://github.com/dcodeIO/protobuf.js#readme) | 1.1.0 | BSD-3-Clause | Copyright (c) 2016, Daniel Wirtz  All rights reserved. |
| [@protobufjs/utf8](https://github.com/dcodeIO/protobuf.js#readme) | 1.1.1 | BSD-3-Clause | Copyright (c) 2016, Daniel Wirtz  All rights reserved. |
| [@radix-ui/number](https://radix-ui.com/primitives) | 1.1.1 | MIT |  |
| [@radix-ui/primitive](https://radix-ui.com/primitives) | 1.1.3 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-arrow](https://radix-ui.com/primitives) | 1.1.7 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-collapsible](https://radix-ui.com/primitives) | 1.1.12 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-collection](https://radix-ui.com/primitives) | 1.1.7 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-compose-refs](https://radix-ui.com/primitives) | 1.1.2 | MIT |  |
| [@radix-ui/react-context](https://radix-ui.com/primitives) | 1.1.2 | MIT |  |
| [@radix-ui/react-context](https://radix-ui.com/primitives) | 1.1.3 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-dialog](https://radix-ui.com/primitives) | 1.1.15 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-direction](https://radix-ui.com/primitives) | 1.1.1 | MIT |  |
| [@radix-ui/react-dismissable-layer](https://radix-ui.com/primitives) | 1.1.11 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-dropdown-menu](https://radix-ui.com/primitives) | 2.1.16 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-focus-guards](https://radix-ui.com/primitives) | 1.1.3 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-focus-scope](https://radix-ui.com/primitives) | 1.1.7 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-hover-card](https://radix-ui.com/primitives) | 1.1.15 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-id](https://radix-ui.com/primitives) | 1.1.1 | MIT |  |
| [@radix-ui/react-menu](https://radix-ui.com/primitives) | 2.1.16 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-popover](https://radix-ui.com/primitives) | 1.1.15 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-popper](https://radix-ui.com/primitives) | 1.2.8 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-portal](https://radix-ui.com/primitives) | 1.1.9 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-presence](https://radix-ui.com/primitives) | 1.1.5 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-primitive](https://radix-ui.com/primitives) | 2.1.3 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-primitive](https://radix-ui.com/primitives) | 2.1.4 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-roving-focus](https://radix-ui.com/primitives) | 1.1.11 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-scroll-area](https://radix-ui.com/primitives) | 1.2.10 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-select](https://radix-ui.com/primitives) | 2.2.6 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-separator](https://radix-ui.com/primitives) | 1.1.8 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-slot](https://radix-ui.com/primitives) | 1.2.3 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-slot](https://radix-ui.com/primitives) | 1.2.4 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-tabs](https://radix-ui.com/primitives) | 1.1.13 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-tooltip](https://radix-ui.com/primitives) | 1.2.8 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-use-callback-ref](https://radix-ui.com/primitives) | 1.1.1 | MIT |  |
| [@radix-ui/react-use-controllable-state](https://radix-ui.com/primitives) | 1.2.2 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-use-effect-event](https://radix-ui.com/primitives) | 0.0.2 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/react-use-escape-keydown](https://radix-ui.com/primitives) | 1.1.1 | MIT |  |
| [@radix-ui/react-use-layout-effect](https://radix-ui.com/primitives) | 1.1.1 | MIT |  |
| [@radix-ui/react-use-previous](https://radix-ui.com/primitives) | 1.1.1 | MIT |  |
| [@radix-ui/react-use-rect](https://radix-ui.com/primitives) | 1.1.1 | MIT |  |
| [@radix-ui/react-use-size](https://radix-ui.com/primitives) | 1.1.1 | MIT |  |
| [@radix-ui/react-visually-hidden](https://radix-ui.com/primitives) | 1.2.3 | MIT | Copyright (c) 2022 WorkOS |
| [@radix-ui/rect](https://radix-ui.com/primitives) | 1.1.1 | MIT |  |
| [@serwist/build](https://serwist.pages.dev) | 9.5.11 | MIT | Copyright (c) 2018-2023 Google LLC, 2019-2023 ShadowWalker https://weiw.io, 2020-2023 Anthony Fu &lt;https://github.com/antfu>, 2023-PRESENT Serwist |
| [@serwist/next](https://serwist.pages.dev) | 9.5.11 | MIT | Copyright (c) 2018-2023 Google LLC, 2019-2023 ShadowWalker https://weiw.io, 2020-2023 Anthony Fu &lt;https://github.com/antfu>, 2023-PRESENT Serwist |
| [@serwist/utils](https://serwist.pages.dev) | 9.5.11 | MIT | Copyright (c) 2018-2023 Google LLC, 2019-2023 ShadowWalker https://weiw.io, 2020-2023 Anthony Fu &lt;https://github.com/antfu>, 2023-PRESENT Serwist |
| [@serwist/webpack-plugin](https://serwist.pages.dev) | 9.5.11 | MIT | Copyright (c) 2018-2023 Google LLC, 2019-2023 ShadowWalker https://weiw.io, 2020-2023 Anthony Fu &lt;https://github.com/antfu>, 2023-PRESENT Serwist |
| [@serwist/window](https://serwist.pages.dev) | 9.5.11 | MIT | Copyright (c) 2018-2023 Google LLC, 2019-2023 ShadowWalker https://weiw.io, 2020-2023 Anthony Fu &lt;https://github.com/antfu>, 2023-PRESENT Serwist |
| [@shikijs/core](https://github.com/shikijs/shiki#readme) | 3.23.0 | MIT | Copyright (c) 2021 Pine Wu; Copyright (c) 2023 Anthony Fu &lt;https://github.com/antfu> |
| [@shikijs/engine-javascript](https://github.com/shikijs/shiki#readme) | 3.23.0 | MIT | Copyright (c) 2021 Pine Wu; Copyright (c) 2023 Anthony Fu &lt;https://github.com/antfu> |
| [@shikijs/engine-oniguruma](https://github.com/shikijs/shiki#readme) | 3.23.0 | MIT | Copyright (c) 2021 Pine Wu; Copyright (c) 2023 Anthony Fu &lt;https://github.com/antfu> |
| [@shikijs/langs](https://github.com/shikijs/shiki#readme) | 3.23.0 | MIT | Copyright (c) 2021 Pine Wu; Copyright (c) 2023 Anthony Fu &lt;https://github.com/antfu> |
| [@shikijs/themes](https://github.com/shikijs/shiki#readme) | 3.23.0 | MIT | Copyright (c) 2021 Pine Wu; Copyright (c) 2023 Anthony Fu &lt;https://github.com/antfu> |
| [@shikijs/types](https://github.com/shikijs/shiki#readme) | 3.23.0 | MIT | Copyright (c) 2021 Pine Wu; Copyright (c) 2023 Anthony Fu &lt;https://github.com/antfu> |
| [@shikijs/vscode-textmate](https://github.com/shikijs/vscode-textmate#readme) | 10.0.2 | MIT | Copyright (c) Microsoft Corporation |
| [@sindresorhus/is](https://github.com/sindresorhus/is#readme) | 7.2.0 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [@smithy/config-resolver](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/config-resolver) | 4.5.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/core](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/core) | 3.24.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/credential-provider-imds](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/credential-provider-imds) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/eventstream-serde-browser](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/eventstream-serde-browser) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/eventstream-serde-config-resolver](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/eventstream-serde-config-resolver) | 4.4.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/eventstream-serde-node](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/eventstream-serde-node) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/fetch-http-handler](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/fetch-http-handler) | 5.4.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/hash-blob-browser](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/hash-blob-browser) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/hash-node](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/hash-node) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/hash-stream-node](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/hash-stream-node) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/invalid-dependency](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/invalid-dependency) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/is-array-buffer](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/is-array-buffer) | 2.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/is-array-buffer](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/is-array-buffer) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/md5-js](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/md5-js) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/middleware-content-length](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/middleware-content-length) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/middleware-endpoint](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/middleware-endpoint) | 4.5.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/middleware-retry](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/middleware-retry) | 4.6.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/middleware-serde](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/middleware-serde) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/middleware-stack](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/middleware-stack) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/node-config-provider](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/node-config-provider) | 4.4.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/node-http-handler](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/node-http-handler) | 4.7.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/property-provider](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/property-provider) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/protocol-http](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/protocol-http) | 5.4.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/querystring-builder](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/querystring-builder) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/shared-ini-file-loader](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/shared-ini-file-loader) | 4.5.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/signature-v4](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/signature-v4) | 5.4.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/smithy-client](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/smithy-client) | 4.13.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/types](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/types) | 4.14.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2019 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/url-parser](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/url-parser) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-base64](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/util-base64) | 4.4.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-body-length-browser](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/util-body-length-browser) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-body-length-node](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/util-body-length-node) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-buffer-from](https://github.com/awslabs/smithy-typescript/tree/main/packages/util-buffer-from) | 2.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-config-provider](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/util-config-provider) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-defaults-mode-browser](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/util-defaults-mode-node) | 4.4.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-defaults-mode-node](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/util-defaults-mode-node) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-endpoints](https://github.com/smithy-lang/smithy-typescript/tree/master/packages/util-endpoints) | 3.5.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2021 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-hex-encoding](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/util-hex-encoding) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-middleware](https://github.com/smithy-lang/smithy-typescript/tree/master/packages/util-middleware) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2021 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-retry](https://github.com/smithy-lang/smithy-typescript/tree/master/packages/util-retry) | 4.4.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2021 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-stream](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/util-stream) | 4.6.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-utf8](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/util-utf8) | 2.3.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-utf8](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/util-utf8) | 4.3.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@smithy/util-waiter](https://github.com/smithy-lang/smithy-typescript/tree/main/packages/util-waiter) | 4.4.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2018-2020 Amazon.com, Inc. or its affiliates. All Rights Reserved. |
| [@speed-highlight/core](https://github.com/speed-highlight/core#readme) | 1.2.15 | CC0-1.0 | Author: matubu |
| [@standard-schema/spec](https://standardschema.dev) | 1.1.0 | MIT | Copyright (c) 2024 Colin McDonnell |
| [@stitches/core](https://stitches.dev/) | 1.2.8 | MIT |  |
| [@stripe/react-stripe-js](https://github.com/stripe/react-stripe-js#readme) | 6.3.0 | MIT | Copyright (c) 2017 Stripe |
| [@stripe/stripe-js](https://stripe.com/docs/js) | 9.4.0 | MIT | Copyright (c) 2017 Stripe |
| [@supabase/auth-js](https://github.com/supabase/supabase-js/tree/master/packages/core/auth-js) | 2.119.1 | MIT | Copyright (c) 2020 Supabase |
| [@supabase/auth-ui-react](https://github.com/supabase-community/auth-ui#readme) | 0.4.7 | MIT | Copyright (c) 2021 Supabase |
| [@supabase/auth-ui-shared](https://github.com/supabase/auth-ui#readme) | 0.1.8 | MIT | Copyright (c) 2021 Supabase |
| [@supabase/functions-js](https://github.com/supabase/supabase-js/tree/master/packages/core/functions-js) | 2.119.1 | MIT | Copyright (c) 2020 Supabase |
| [@supabase/phoenix](https://github.com/supabase/phoenix#readme) | 0.4.5 | MIT | Copyright (c) 2014 Chris McCord |
| [@supabase/postgrest-js](https://github.com/supabase/supabase-js/tree/master/packages/core/postgrest-js) | 2.119.1 | MIT | Copyright (c) 2020 Supabase |
| [@supabase/realtime-js](https://github.com/supabase/supabase-js/tree/master/packages/core/realtime-js) | 2.119.1 | MIT | Copyright (c) 2020 Supabase |
| [@supabase/storage-js](https://github.com/supabase/supabase-js/tree/master/packages/core/storage-js) | 2.119.1 | MIT | Copyright (c) 2020 Supabase |
| [@supabase/supabase-js](https://github.com/supabase/supabase-js/tree/master/packages/core/supabase-js) | 2.119.1 | MIT | Copyright (c) 2020 Supabase |
| [@swc/helpers](https://swc.rs) | 0.5.23 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2024 SWC contributors. |
| [@tauri-apps/api](https://github.com/tauri-apps/tauri#readme) | 2.10.1 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [@tauri-apps/api](https://github.com/tauri-apps/tauri#readme) | 2.11.1 | Apache-2.0 OR MIT | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2017 - Present Tauri Apps Contributors |
| [@tauri-apps/plugin-biometric](https://github.com/tauri-apps/plugins-workspace#readme) | 2.3.3 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-cli](https://github.com/tauri-apps/plugins-workspace#readme) | 2.4.1 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-clipboard-manager](https://github.com/tauri-apps/plugins-workspace#readme) | 2.3.3 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-deep-link](https://github.com/tauri-apps/plugins-workspace#readme) | 2.4.10 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-dialog](https://github.com/tauri-apps/plugins-workspace#readme) | 2.7.3 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-fs](https://github.com/tauri-apps/plugins-workspace#readme) | 2.5.2 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-haptics](https://github.com/tauri-apps/plugins-workspace#readme) | 2.3.3 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-http](https://github.com/tauri-apps/plugins-workspace#readme) | 2.6.0 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-log](https://github.com/tauri-apps/plugins-workspace#readme) | 2.9.1 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-opener](https://github.com/tauri-apps/plugins-workspace#readme) | 2.5.5 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-os](https://github.com/tauri-apps/plugins-workspace#readme) | 2.3.2 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-process](https://github.com/tauri-apps/plugins-workspace#readme) | 2.3.1 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-shell](https://github.com/tauri-apps/plugins-workspace#readme) | 2.3.6 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-updater](https://github.com/tauri-apps/plugins-workspace#readme) | 2.11.0 | MIT OR Apache-2.0 |  |
| [@tauri-apps/plugin-websocket](https://github.com/tauri-apps/plugins-workspace#readme) | 2.4.3 | MIT OR Apache-2.0 |  |
| [@tokenizer/inflate](https://github.com/Borewit/tokenizer-inflate#readme) | 0.4.1 | MIT | Copyright (c) 2024, Borewit |
| [@tokenizer/token](https://github.com/Borewit/tokenizer-token#readme) | 0.3.0 | MIT | Author: Borewit |
| [@tsconfig/node18](https://github.com/tsconfig/bases#readme) | 18.2.7 | MIT | Copyright (c) Microsoft Corporation. |
| [@tybys/wasm-util](https://github.com/toyobayashi/wasm-util#readme) | 0.10.2 | MIT | Author: toyobayashi |
| [@types/d3](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3) | 7.4.3 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-array](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-array) | 3.2.2 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-axis](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-axis) | 3.0.6 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-brush](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-brush) | 3.0.6 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-chord](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-chord) | 3.0.6 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-color](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-color) | 3.1.3 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-contour](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-contour) | 3.0.6 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-delaunay](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-delaunay) | 6.0.4 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-dispatch](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-dispatch) | 3.0.7 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-drag](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-drag) | 3.0.7 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-dsv](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-dsv) | 3.0.7 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-ease](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-ease) | 3.0.2 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-fetch](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-fetch) | 3.0.7 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-force](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-force) | 3.0.10 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-format](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-format) | 3.0.4 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-geo](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-geo) | 3.1.0 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-hierarchy](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-hierarchy) | 3.1.7 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-interpolate](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-interpolate) | 3.0.4 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-path](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-path) | 3.1.1 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-polygon](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-polygon) | 3.0.2 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-quadtree](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-quadtree) | 3.0.6 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-random](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-random) | 3.0.3 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-scale](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-scale) | 4.0.9 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-scale-chromatic](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-scale-chromatic) | 3.1.0 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-selection](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-selection) | 3.0.11 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-shape](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-shape) | 3.1.8 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-time](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-time) | 3.0.4 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-time-format](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-time-format) | 4.0.3 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-timer](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-timer) | 3.0.2 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-transition](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-transition) | 3.0.9 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/d3-zoom](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/d3-zoom) | 3.0.8 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/debug](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/debug) | 4.1.13 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/eslint](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/eslint) | 9.6.1 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/eslint-scope](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/eslint-scope) | 3.7.7 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/estree](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/estree) | 1.0.9 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/estree-jsx](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/estree-jsx) | 1.0.5 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/geojson](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/geojson) | 7946.0.16 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/hast](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/hast) | 3.0.4 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/json-schema](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/json-schema) | 7.0.15 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/katex](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/katex) | 0.16.8 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/mdast](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/mdast) | 4.0.4 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/ms](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/ms) | 2.1.0 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/node](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/node) | 18.19.130 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/node](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/node) | 22.19.19 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/node-fetch](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/node-fetch) | 2.6.13 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/react](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/react) | 19.2.14 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/react-dom](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/react-dom) | 19.2.3 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/trusted-types](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/trusted-types) | 2.0.7 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/unist](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/unist) | 2.0.11 | MIT | Copyright (c) Microsoft Corporation. |
| [@types/unist](https://github.com/DefinitelyTyped/DefinitelyTyped/tree/master/types/unist) | 3.0.3 | MIT | Copyright (c) Microsoft Corporation. |
| [@typescript/typescript-win32-x64](https://www.typescriptlang.org/) | 7.0.2 | Apache-2.0 | Copyright (c) 1991-2017 Unicode, Inc. All rights reserved.; Copyright © 2018 WHATWG (Apple, Google, Mozilla, Microsoft). This work is licensed under a Creative Commons Attribution 4.0 International License: Attribution 4.0 International; Copyright (c) 2018 The Khronos Group Inc.; Copyright (c) 2019, Jeff Wendling; Copyright (c) 2012-2014, Yann Collet; Copyright 2010 The Go Authors |
| [@ungap/structured-clone](https://github.com/ungap/structured-clone#readme) | 1.3.1 | ISC | Copyright (c) 2021, Andrea Giammarchi, &#64;WebReflection |
| [@upsetjs/venn.js](https://github.com/upsetjs/venn.js) | 2.0.0 | MIT | Copyright (c) 2013 Ben Frederickson; Copyright (c) 2021 Samuel Gratzl |
| [@vercel/oidc](https://vercel.com) | 3.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2017 Vercel, Inc. |
| [@webassemblyjs/ast](https://github.com/xtuc/webassemblyjs#readme) | 1.14.1 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/floating-point-hex-parser](https://github.com/xtuc/webassemblyjs#readme) | 1.13.2 | MIT | Copyright (c) 2017 Mauro Bringolf |
| [@webassemblyjs/helper-api-error](https://github.com/xtuc/webassemblyjs#readme) | 1.13.2 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/helper-buffer](https://github.com/xtuc/webassemblyjs#readme) | 1.14.1 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/helper-numbers](https://github.com/xtuc/webassemblyjs#readme) | 1.13.2 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/helper-wasm-bytecode](https://github.com/xtuc/webassemblyjs#readme) | 1.13.2 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/helper-wasm-section](https://github.com/xtuc/webassemblyjs#readme) | 1.14.1 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/ieee754](https://github.com/xtuc/webassemblyjs#readme) | 1.13.2 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/leb128](https://github.com/xtuc/webassemblyjs#readme) | 1.13.2 | Apache-2.0 | Copyright 2012 The Obvious Corporation.; (c) You must retain, in the Source form of any Derivative Works |
| [@webassemblyjs/utf8](https://github.com/xtuc/webassemblyjs#readme) | 1.13.2 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/wasm-edit](https://github.com/xtuc/webassemblyjs#readme) | 1.14.1 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/wasm-gen](https://github.com/xtuc/webassemblyjs#readme) | 1.14.1 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/wasm-opt](https://github.com/xtuc/webassemblyjs#readme) | 1.14.1 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/wasm-parser](https://github.com/xtuc/webassemblyjs#readme) | 1.14.1 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@webassemblyjs/wast-printer](https://github.com/xtuc/webassemblyjs#readme) | 1.14.1 | MIT | Copyright (c) 2018 Sven Sauleau |
| [@xmldom/xmldom](https://github.com/xmldom/xmldom) | 0.8.15 | MIT | Copyright 2019 - present Christopher J. Brody and other contributors, as listed in: https://github.com/xmldom/xmldom/graphs/contributors; Copyright 2012 - 2017 &#64;jindw and other contributors, as listed in: https://github.com/jindw/xmldom/graphs/contributors |
| [@xtuc/ieee754](https://github.com/feross/ieee754#readme) | 1.2.0 | BSD-3-Clause | Copyright (c) 2008, Fair Oaks Labs, Inc. |
| [@xtuc/long](https://github.com/dcodeIO/long.js#readme) | 4.2.2 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [@zip.js/zip.js](https://gildas-lormeau.github.io/zip.js) | 2.8.26 | BSD-3-Clause | Copyright (c) 2023, Gildas Lormeau |
| [a-sync-waterfall](https://github.com/hydiak/a-sync-waterfall) | 1.0.1 | MIT | Copyright (c) 2013 Elan Shanker |
| [abort-controller](https://github.com/mysticatea/abort-controller#readme) | 3.0.0 | MIT | Copyright (c) 2017 Toru Nagashima |
| [abortcontroller-polyfill](https://github.com/mo/abortcontroller-polyfill#readme) | 1.7.8 | MIT | Copyright (c) 2017 molsson |
| [accepts](https://github.com/jshttp/accepts#readme) | 2.0.0 | MIT | Copyright (c) 2014 Jonathan Ong; Copyright (c) 2015 Douglas Christopher Wilson |
| [acorn](https://github.com/acornjs/acorn) | 8.16.0 | MIT | Copyright (C) 2012-2022 by various contributors (see AUTHORS) |
| [acorn-import-phases](https://github.com/nicolo-ribaudo/acorn-import-phases#readme) | 1.0.4 | MIT | Copyright (c) 2025 Nicolò Ribaudo |
| [agent-base](https://github.com/TooTallNate/proxy-agents#readme) | 7.1.4 | MIT | Copyright (c) 2013 Nathan Rajlich |
| [agentkeepalive](https://github.com/node-modules/agentkeepalive#readme) | 4.6.0 | MIT | Copyright(c) node-modules and other contributors.; Copyright(c) 2012 - 2015 fengmk2 |
| [ai](https://ai-sdk.dev/docs) | 6.0.299 | Apache-2.0 | Copyright 2023 Vercel, Inc. |
| [ai-sdk-ollama](https://github.com/jagreehal/ai-sdk-ollama) | 3.8.4 | MIT | Copyright (c) Jag Reehal 2025 |
| [ajv](https://ajv.js.org) | 8.20.0 | MIT | Copyright (c) 2015-2021 Evgeny Poberezkin |
| [ajv-formats](https://github.com/ajv-validator/ajv-formats#readme) | 2.1.1 | MIT | Copyright (c) 2020 Evgeny Poberezkin |
| [ajv-keywords](https://github.com/epoberezkin/ajv-keywords#readme) | 5.1.0 | MIT | Copyright (c) 2016 Evgeny Poberezkin |
| [ansi-colors](https://github.com/doowb/ansi-colors) | 4.1.3 | MIT | Copyright (c) 2015-present, Brian Woodward. |
| [ansi-regex](https://github.com/chalk/ansi-regex#readme) | 5.0.1 | MIT | Copyright (c) Sindre Sorhus (sindresorhus.com) |
| [ansi-regex](https://github.com/chalk/ansi-regex#readme) | 6.2.2 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [ansi-styles](https://github.com/chalk/ansi-styles#readme) | 6.2.3 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [anymatch](https://github.com/micromatch/anymatch) | 3.1.3 | ISC | Copyright (c) 2019 Elan Shanker, Paul Miller (https://paulmillr.com) |
| [anynum](https://github.com/NaturalIntelligence/anynum#readme) | 1.0.1 | MIT | Copyright (c) 2026 Natural Intelligence |
| [app-store-server-api](https://github.com/agisboye/app-store-server-api) | 0.17.3 | MIT | Copyright (c) 2021 August Heegaard |
| [argparse](https://github.com/nodeca/argparse#readme) | 1.0.10 | MIT | Copyright (C) 2012 by Vitaly Puzrin |
| [aria-hidden](https://github.com/theKashey/aria-hidden#readme) | 1.2.6 | MIT | Copyright (c) 2017 Anton Korzunov |
| [array-timsort](https://github.com/kaelzhang/node-array-timsort) | 1.0.3 | MIT | Copyright (c) 2015 Marco Ziccardi |
| [asap](https://github.com/kriskowal/asap#readme) | 2.0.6 | MIT | Copyright 2009–2014 Contributors. All rights reserved. |
| [assistant-cloud](https://www.assistant-ui.com/) | 0.1.27 | MIT | Copyright (c) 2025 AgentbaseAI Inc. |
| [assistant-stream](https://www.assistant-ui.com/) | 0.2.47 | MIT | Copyright (c) 2025 AgentbaseAI Inc. |
| [assistant-stream](https://www.assistant-ui.com/) | 0.3.13 | MIT | Copyright (c) 2025 AgentbaseAI Inc. |
| [asynckit](https://github.com/alexindigo/asynckit#readme) | 0.4.0 | MIT | Copyright (c) 2016 Alex Indigo |
| [aws4fetch](https://github.com/mhart/aws4fetch#readme) | 1.0.20 | MIT | Copyright 2018 Michael Hart |
| [bail](https://github.com/wooorm/bail#readme) | 2.0.2 | MIT | Copyright (c) 2015 Titus Wormer |
| [balanced-match](https://github.com/juliangruber/balanced-match#readme) | 4.0.4 | MIT |  |
| [base64-js](https://github.com/beatgammit/base64-js) | 1.5.1 | MIT | Copyright (c) 2014 Jameson Little |
| [baseline-browser-mapping](https://github.com/web-platform-dx/baseline-browser-mapping#readme) | 2.11.21 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [bignumber.js](https://github.com/MikeMcl/bignumber.js#readme) | 9.3.1 | MIT | Copyright © `&lt;2025>` `Michael Mclaughlin` |
| [binary-extensions](https://github.com/sindresorhus/binary-extensions#readme) | 2.3.0 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com); Copyright (c) Paul Miller (https://paulmillr.com) |
| [blake3-wasm](https://github.com/connor4312/blake3#readme) | 2.1.5 | MIT | Copyright (c) 2019 Connor Peet |
| [bluebird](https://github.com/petkaantonov/bluebird) | 3.4.7 | MIT | Copyright (c) 2013-2015 Petka Antonov |
| [body-parser](https://github.com/expressjs/body-parser#readme) | 2.4.0 | MIT | Copyright (c) 2014 Jonathan Ong; Copyright (c) 2014-2015 Douglas Christopher Wilson |
| [bowser](https://github.com/bowser-js/bowser) | 2.14.1 | MIT | Copyright 2015, Dustin Diaz (the "Original Author") |
| [brace-expansion](https://github.com/juliangruber/brace-expansion#readme) | 5.0.12 | MIT | Copyright Julian Gruber |
| [braces](https://github.com/micromatch/braces) | 3.0.3 | MIT | Copyright (c) 2014-present, Jon Schlinkert. |
| [browserslist](https://github.com/browserslist/browserslist#readme) | 4.28.8 | MIT | Copyright 2014 Andrey Sitnik and other contributors |
| [buffer](https://github.com/feross/buffer) | 6.0.3 | MIT | Copyright (c) Feross Aboukhadijeh, and other contributors. |
| [buffer-equal-constant-time](https://github.com/goinstant/buffer-equal-constant-time#readme) | 1.0.1 | BSD-3-Clause | Copyright (c) 2013, GoInstant Inc., a salesforce.com company |
| [buffer-from](https://github.com/LinusU/buffer-from#readme) | 1.1.2 | MIT | Copyright (c) 2016, 2018 Linus Unnebäck |
| [bytes](https://github.com/visionmedia/bytes.js#readme) | 3.1.2 | MIT | Copyright (c) 2012-2014 TJ Holowaychuk; Copyright (c) 2015 Jed Watson |
| [call-bind-apply-helpers](https://github.com/ljharb/call-bind-apply-helpers#readme) | 1.0.2 | MIT | Copyright (c) 2024 Jordan Harband |
| [call-bound](https://github.com/ljharb/call-bound#readme) | 1.0.4 | MIT | Copyright (c) 2024 Jordan Harband |
| [caniuse-lite](https://github.com/browserslist/caniuse-lite#readme) | 1.0.30001810 | CC-BY-4.0 | Author: Ben Briggs |
| [ccount](https://github.com/wooorm/ccount#readme) | 2.0.1 | MIT | Copyright (c) 2015 Titus Wormer |
| [chalk](https://github.com/chalk/chalk#readme) | 5.6.2 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [character-entities](https://github.com/wooorm/character-entities#readme) | 2.0.2 | MIT | Copyright (c) 2015 Titus Wormer |
| [character-entities-html4](https://github.com/wooorm/character-entities-html4#readme) | 2.1.0 | MIT | Copyright (c) 2015 Titus Wormer |
| [character-entities-legacy](https://github.com/wooorm/character-entities-legacy#readme) | 3.0.0 | MIT | Copyright (c) 2015 Titus Wormer |
| [character-reference-invalid](https://github.com/wooorm/character-reference-invalid#readme) | 2.0.1 | MIT | Copyright (c) 2015 Titus Wormer |
| [chokidar](https://github.com/paulmillr/chokidar) | 3.6.0 | MIT | Copyright (c) 2012-2019 Paul Miller (https://paulmillr.com), Elan Shanker |
| [chrome-trace-event](https://github.com/samccone/chrome-trace-event#readme) | 1.0.4 | MIT | Copyright (c) 2015 Joyent Inc. All rights reserved. |
| [ci-info](https://github.com/watson/ci-info) | 4.4.0 | MIT | Copyright (c) 2016 Thomas Watson Steen |
| [class-variance-authority](https://github.com/joe-bell/cva#readme) | 0.7.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2022 Joe Bell |
| [classnames](https://github.com/JedWatson/classnames#readme) | 2.5.1 | MIT | Copyright (c) 2018 Jed Watson |
| [client-only](https://reactjs.org/) | 0.0.1 | MIT |  |
| [cliui](https://github.com/yargs/cliui#readme) | 9.0.1 | ISC | Copyright (c) 2015, Contributors |
| [cloudflare](https://github.com/cloudflare/cloudflare-typescript#readme) | 4.5.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2025 Cloudflare |
| [clsx](https://github.com/lukeed/clsx#readme) | 2.1.1 | MIT | Copyright (c) Luke Edwards (lukeed.com) |
| [cmdk](https://github.com/pacocoursey/cmdk#readme) | 1.1.1 | MIT | Copyright (c) 2022 Paco Coursey |
| [collapse-white-space](https://github.com/wooorm/collapse-white-space#readme) | 2.1.0 | MIT | Copyright (c) 2015 Titus Wormer |
| [combined-stream](https://github.com/felixge/node-combined-stream) | 1.0.8 | MIT | Copyright (c) 2011 Debuggable Limited |
| [comma-separated-tokens](https://github.com/wooorm/comma-separated-tokens#readme) | 2.0.3 | MIT | Copyright (c) 2016 Titus Wormer |
| [commander](https://github.com/tj/commander.js#readme) | 15.0.0 | MIT | Copyright (c) 2011 TJ Holowaychuk |
| [commander](https://github.com/tj/commander.js#readme) | 2.20.3 | MIT | Copyright (c) 2011 TJ Holowaychuk |
| [commander](https://github.com/tj/commander.js#readme) | 5.1.0 | MIT | Copyright (c) 2011 TJ Holowaychuk |
| [commander](https://github.com/tj/commander.js#readme) | 7.2.0 | MIT | Copyright (c) 2011 TJ Holowaychuk |
| [comment-json](https://github.com/kaelzhang/node-comment-json#readme) | 4.6.2 | MIT | Copyright (c) 2013 kaelzhang &lt;>, contributors |
| [common-tags](https://github.com/zspecza/common-tags) | 1.8.2 | MIT | Copyright © Declan de Wet |
| [construct-style-sheets-polyfill](https://github.com/calebdwilliams/construct-style-sheets#readme) | 3.1.0 | MIT | Copyright 2019 Caleb Williamsgit st |
| [content-disposition](https://github.com/jshttp/content-disposition#readme) | 1.1.0 | MIT | Copyright (c) 2014-2017 Douglas Christopher Wilson |
| [content-type](https://github.com/jshttp/content-type#readme) | 1.0.5 | MIT | Copyright (c) 2015 Douglas Christopher Wilson |
| [content-type](https://github.com/jshttp/content-type#readme) | 2.0.0 | MIT | Copyright (c) 2015 Douglas Christopher Wilson |
| [content-type](https://github.com/jshttp/content-type#readme) | 2.1.0 | MIT | Copyright (c) 2015 Douglas Christopher Wilson |
| [content-type](https://github.com/jshttp/content-type#readme) | 3.1.1 | MIT | Copyright (c) 2015 Douglas Christopher Wilson |
| [convert-source-map](https://github.com/thlorenz/convert-source-map) | 2.0.0 | MIT | Copyright 2013 Thorsten Lorenz. |
| [cookie](https://github.com/jshttp/cookie#readme) | 0.7.2 | MIT | Copyright (c) 2012-2014 Roman Shtylman; Copyright (c) 2015 Douglas Christopher Wilson |
| [cookie](https://github.com/jshttp/cookie#readme) | 1.1.1 | MIT | Copyright (c) 2012-2014 Roman Shtylman; Copyright (c) 2015 Douglas Christopher Wilson |
| [cookie-signature](https://github.com/visionmedia/node-cookie-signature#readme) | 1.2.2 | MIT | Copyright (c) 2012–2024 LearnBoost and other contributors |
| [core-js](https://core-js.io) | 3.49.0 | MIT | Copyright (c) 2013–2025 Denis Pushkarev (zloirock.ru); Copyright (c) 2025–2026 CoreJS Company (core-js.io) |
| [core-util-is](https://github.com/isaacs/core-util-is#readme) | 1.0.3 | MIT | Copyright Node.js contributors. All rights reserved. |
| [cors](https://github.com/expressjs/cors#readme) | 2.8.6 | MIT | Copyright (c) 2013 Troy Goode |
| [cose-base](https://github.com/iVis-at-Bilkent/cose-base#readme) | 1.0.3 | MIT | Copyright (c) 2019 - present, iVis&#64;Bilkent. |
| [cose-base](https://github.com/iVis-at-Bilkent/cose-base#readme) | 2.2.0 | MIT | Copyright (c) 2019 - present, iVis&#64;Bilkent. |
| [css-mediaquery](https://github.com/ericf/css-mediaquery) | 0.1.2 | BSD | Copyright 2014 Yahoo! Inc. |
| [csstype](https://github.com/frenic/csstype#readme) | 3.2.3 | MIT | Copyright (c) 2017-2018 Fredrik Nicol |
| [cytoscape](http://js.cytoscape.org) | 3.33.3 | MIT | Copyright (c) 2016-2026, The Cytoscape Consortium. |
| [cytoscape-cose-bilkent](https://github.com/cytoscape/cytoscape.js-cose-bilkent) | 4.1.0 | MIT | Copyright (c) 2016-2018, The Cytoscape Consortium. |
| [cytoscape-fcose](https://github.com/iVis-at-Bilkent/cytoscape.js-fcose) | 2.2.0 | MIT | Copyright (c) 2018 - present, iVis-at-Bilkent. |
| [d3](https://d3js.org) | 7.9.0 | ISC | Copyright 2010-2023 Mike Bostock |
| [d3-array](https://d3js.org/d3-array/) | 2.12.1 | BSD-3-Clause | Copyright 2010-2020 Mike Bostock |
| [d3-array](https://d3js.org/d3-array/) | 3.2.4 | ISC | Copyright 2010-2023 Mike Bostock |
| [d3-axis](https://d3js.org/d3-axis/) | 3.0.0 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-brush](https://d3js.org/d3-brush/) | 3.0.0 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-chord](https://d3js.org/d3-chord/) | 3.0.1 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-color](https://d3js.org/d3-color/) | 3.1.0 | ISC | Copyright 2010-2022 Mike Bostock |
| [d3-contour](https://d3js.org/d3-contour/) | 4.0.2 | ISC | Copyright 2012-2023 Mike Bostock |
| [d3-delaunay](https://github.com/d3/d3-delaunay) | 6.0.4 | ISC | Copyright 2018-2021 Observable, Inc.; Copyright 2021 Mapbox |
| [d3-dispatch](https://d3js.org/d3-dispatch/) | 3.0.1 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-drag](https://d3js.org/d3-drag/) | 3.0.0 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-dsv](https://d3js.org/d3-dsv/) | 3.0.1 | ISC | Copyright 2013-2021 Mike Bostock |
| [d3-ease](https://d3js.org/d3-ease/) | 3.0.1 | BSD-3-Clause | Copyright 2010-2021 Mike Bostock; Copyright 2001 Robert Penner |
| [d3-fetch](https://d3js.org/d3-fetch/) | 3.0.1 | ISC | Copyright 2016-2021 Mike Bostock |
| [d3-force](https://d3js.org/d3-force/) | 3.0.0 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-format](https://d3js.org/d3-format/) | 3.1.2 | ISC | Copyright 2010-2026 Mike Bostock |
| [d3-geo](https://d3js.org/d3-geo/) | 3.1.1 | ISC | Copyright 2010-2024 Mike Bostock; Copyright 2008-2012 Charles Karney |
| [d3-hierarchy](https://d3js.org/d3-hierarchy/) | 3.1.2 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-interpolate](https://d3js.org/d3-interpolate/) | 3.0.1 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-path](https://d3js.org/d3-path/) | 1.0.9 | BSD-3-Clause | Copyright 2015-2016 Mike Bostock |
| [d3-path](https://d3js.org/d3-path/) | 3.1.0 | ISC | Copyright 2015-2022 Mike Bostock |
| [d3-polygon](https://d3js.org/d3-polygon/) | 3.0.1 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-quadtree](https://d3js.org/d3-quadtree/) | 3.0.1 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-random](https://d3js.org/d3-random/) | 3.0.1 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-sankey](https://github.com/d3/d3-sankey) | 0.12.3 | BSD-3-Clause | Copyright 2015, Mike Bostock |
| [d3-scale](https://d3js.org/d3-scale/) | 4.0.2 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-scale-chromatic](https://d3js.org/d3-scale-chromatic/) | 3.1.0 | ISC | Copyright 2010-2024 Mike Bostock; Copyright 2002 Cynthia Brewer, Mark Harrower, and The Pennsylvania State University |
| [d3-selection](https://d3js.org/d3-selection/) | 3.0.0 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-shape](https://d3js.org/d3-shape/) | 1.3.7 | BSD-3-Clause | Copyright 2010-2015 Mike Bostock |
| [d3-shape](https://d3js.org/d3-shape/) | 3.2.0 | ISC | Copyright 2010-2022 Mike Bostock |
| [d3-time](https://d3js.org/d3-time/) | 3.1.0 | ISC | Copyright 2010-2022 Mike Bostock |
| [d3-time-format](https://d3js.org/d3-time-format/) | 4.1.0 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-timer](https://d3js.org/d3-timer/) | 3.0.1 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-transition](https://d3js.org/d3-transition/) | 3.0.1 | ISC | Copyright 2010-2021 Mike Bostock |
| [d3-zoom](https://d3js.org/d3-zoom/) | 3.0.0 | ISC | Copyright 2010-2021 Mike Bostock |
| [dagre-d3-es](https://github.com/tbo47/dagre-es#readme) | 7.0.14 | MIT | Copyright (c) 2022-2024 Thibaut Lassalle, David Newell, Alois Klink, Sidharth Vinod and dagre-es contributors |
| [data-uri-to-buffer](https://github.com/TooTallNate/node-data-uri-to-buffer) | 4.0.1 | MIT | Author: Nathan Rajlich |
| [dayjs](https://day.js.org) | 1.11.20 | MIT | Copyright (c) 2018-present, iamkun |
| [debug](https://github.com/debug-js/debug#readme) | 4.4.3 | MIT | Copyright (c) 2014-2017 TJ Holowaychuk; Copyright (c) 2018-2021 Josh Junon |
| [decode-named-character-reference](https://github.com/wooorm/decode-named-character-reference#readme) | 1.3.0 | MIT | Copyright (c) Titus Wormer |
| [delaunator](https://github.com/mapbox/delaunator#readme) | 5.1.0 | ISC | Copyright (c) 2026, Mapbox |
| [delayed-stream](https://github.com/felixge/node-delayed-stream) | 1.0.0 | MIT | Copyright (c) 2011 Debuggable Limited |
| [depd](https://github.com/dougwilson/nodejs-depd#readme) | 2.0.0 | MIT | Copyright (c) 2014-2018 Douglas Christopher Wilson |
| [dequal](https://github.com/lukeed/dequal#readme) | 2.0.3 | MIT | Copyright (c) Luke Edwards (lukeed.com) |
| [detect-libc](https://github.com/lovell/detect-libc#readme) | 2.1.2 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [detect-node-es](https://github.com/thekashey/detect-node) | 1.1.0 | MIT | Copyright (c) 2017 Ilya Kantor |
| [devlop](https://github.com/wooorm/devlop#readme) | 1.1.0 | MIT | Copyright (c) 2023 Titus Wormer |
| [dingbat-to-unicode](https://github.com/mwilliamson/dingbat-to-unicode#readme) | 1.0.1 | BSD-2-Clause | Author: Michael Williamson |
| [dompurify](https://github.com/cure53/DOMPurify) | 3.4.17 | (MPL-2.0 OR Apache-2.0) | (c) You must retain, in the Source form of any Derivative Works; (c) under Patent Claims infringed by Covered Software in the absence of |
| [duck](https://github.com/mwilliamson/duck.js#readme) | 0.1.12 | BSD | Copyright (c) 2013, Michael Williamson |
| [dunder-proto](https://github.com/es-shims/dunder-proto#readme) | 1.0.1 | MIT | Copyright (c) 2024 ECMAScript Shims |
| [duplexer](https://github.com/Raynos/duplexer) | 0.1.2 | MIT | Copyright (c) 2012 Raynos. |
| [ecdsa-sig-formatter](https://github.com/Brightspace/node-ecdsa-sig-formatter#readme) | 1.0.11 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2015 D2L Corporation |
| [ee-first](https://github.com/jonathanong/ee-first#readme) | 1.1.1 | MIT | Copyright (c) 2014 Jonathan Ong |
| [electron-to-chromium](https://github.com/Kilian/electron-to-chromium#readme) | 1.5.422 | ISC | Copyright 2018 Kilian Valkhof |
| [emoji-regex](https://mths.be/emoji-regex) | 10.6.0 | MIT | Copyright Mathias Bynens &lt;https://mathiasbynens.be/> |
| [encodeurl](https://github.com/pillarjs/encodeurl#readme) | 2.0.0 | MIT | Copyright (c) 2016 Douglas Christopher Wilson |
| [enhanced-resolve](http://github.com/webpack/enhanced-resolve) | 5.21.3 | MIT | Copyright JS Foundation and other contributors |
| [enquirer](https://github.com/enquirer/enquirer) | 2.4.1 | MIT | Copyright (c) 2016-present, Jon Schlinkert. |
| [entities](https://github.com/fb55/entities#readme) | 6.0.1 | BSD-2-Clause | Copyright (c) Felix Böhm |
| [error-stack-parser-es](https://github.com/antfu/error-stack-parser-es#readme) | 1.0.5 | MIT | Copyright (c) 2023-PRESENT Anthony Fu &lt;https://github.com/antfu>; Copyright (c) 2017 Eric Wendelin and other contributors |
| [es-define-property](https://github.com/ljharb/es-define-property#readme) | 1.0.1 | MIT | Copyright (c) 2024 Jordan Harband |
| [es-errors](https://github.com/ljharb/es-errors#readme) | 1.3.0 | MIT | Copyright (c) 2024 Jordan Harband |
| [es-module-lexer](https://github.com/guybedford/es-module-lexer#readme) | 2.1.0 | MIT | Copyright (C) 2018-2022 Guy Bedford |
| [es-object-atoms](https://github.com/ljharb/es-object-atoms#readme) | 1.1.1 | MIT | Copyright (c) 2024 Jordan Harband |
| [es-set-tostringtag](https://github.com/es-shims/es-set-tostringtag#readme) | 2.1.0 | MIT | Copyright (c) 2022 ECMAScript Shims |
| [es-toolkit](https://es-toolkit.dev) | 1.46.1 | MIT | Copyright (c) 2024 Viva Republica, Inc; Copyright OpenJS Foundation and other contributors |
| [esbuild](https://github.com/evanw/esbuild#readme) | 0.28.1 | MIT | Copyright (c) 2020 Evan Wallace |
| [escalade](https://github.com/lukeed/escalade#readme) | 3.2.0 | MIT | Copyright (c) Luke Edwards (lukeed.com) |
| [escape-html](https://github.com/component/escape-html#readme) | 1.0.3 | MIT | Copyright (c) 2012-2013 TJ Holowaychuk; Copyright (c) 2015 Andreas Lubbe; Copyright (c) 2015 Tiancheng "Timothy" Gu |
| [escape-string-regexp](https://github.com/sindresorhus/escape-string-regexp#readme) | 5.0.0 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [eslint-scope](http://github.com/eslint/eslint-scope) | 5.1.1 | BSD-2-Clause | Copyright JS Foundation and other contributors, https://js.foundation; Copyright (C) 2012-2013 Yusuke Suzuki (twitter: &#64;Constellation) and other contributors. |
| [esprima](http://esprima.org) | 4.0.1 | BSD-2-Clause | Copyright JS Foundation and other contributors, https://js.foundation |
| [esrecurse](https://github.com/estools/esrecurse) | 4.3.0 | BSD-2-Clause |  |
| [estraverse](https://github.com/estools/estraverse) | 4.3.0 | BSD-2-Clause |  |
| [estraverse](https://github.com/estools/estraverse) | 5.3.0 | BSD-2-Clause |  |
| [estree-util-is-identifier-name](https://github.com/syntax-tree/estree-util-is-identifier-name#readme) | 3.0.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [etag](https://github.com/jshttp/etag#readme) | 1.8.1 | MIT | Copyright (c) 2014-2016 Douglas Christopher Wilson |
| [event-target-shim](https://github.com/mysticatea/event-target-shim) | 5.0.1 | MIT | Copyright (c) 2015 Toru Nagashima |
| [events](https://github.com/Gozala/events#readme) | 3.3.0 | MIT | Copyright Joyent, Inc. and other Node contributors. |
| [eventsource-parser](https://github.com/rexxars/eventsource-parser#readme) | 3.0.8 | MIT | Copyright (c) 2026 Espen Hovlandsdal |
| [express](https://expressjs.com/) | 5.2.1 | MIT | Copyright (c) 2009-2014 TJ Holowaychuk; Copyright (c) 2013-2014 Roman Shtylman; Copyright (c) 2014-2015 Douglas Christopher Wilson |
| [extend](https://github.com/justmoon/node-extend#readme) | 3.0.2 | MIT | Copyright (c) 2014 Stefan Thomas |
| [fast-deep-equal](https://github.com/epoberezkin/fast-deep-equal#readme) | 3.1.3 | MIT | Copyright (c) 2017 Evgeny Poberezkin |
| [fast-uri](https://github.com/fastify/fast-uri) | 3.1.9 | BSD-3-Clause | Copyright (c) 2011-2021, Gary Court until https://github.com/garycourt/uri-js/commit/a1acf730b4bba3f1097c9f52e7d9d3aba8cdcaae; Copyright (c) 2021-present The Fastify team &lt;https://github.com/fastify/fastify#team> |
| [fast-xml-builder](https://github.com/NaturalIntelligence/fast-xml-builder#readme) | 1.3.2 | MIT | Copyright (c) 2026 Natural Intelligence |
| [fast-xml-parser](https://github.com/NaturalIntelligence/fast-xml-parser#readme) | 5.12.1 | MIT | Copyright (c) 2017 Amit Kumar Gupta |
| [fetch-blob](https://github.com/node-fetch/fetch-blob#readme) | 3.2.0 | MIT | Copyright (c) 2019 David Frank |
| [fflate](https://101arrowz.github.io/fflate) | 0.4.9 | MIT | Copyright (c) 2020 Arjun Barrett |
| [fflate](https://101arrowz.github.io/fflate) | 0.8.3 | MIT | Copyright (c) 2026 Arjun Barrett |
| [file-type](https://github.com/sindresorhus/file-type#readme) | 22.1.1 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [fill-range](https://github.com/jonschlinkert/fill-range) | 7.1.1 | MIT | Copyright (c) 2014-present, Jon Schlinkert. |
| [finalhandler](https://github.com/pillarjs/finalhandler#readme) | 2.1.1 | MIT | Copyright (c) 2014-2022 Douglas Christopher Wilson |
| [form-data](https://github.com/form-data/form-data#readme) | 4.0.6 | MIT | Copyright (c) 2012 Felix Geisendörfer and contributors |
| [form-data-encoder](https://github.com/octet-stream/form-data-encoder#readme) | 1.7.2 | MIT | Copyright (c) 2021-present Nick K. |
| [formdata-node](https://github.com/octet-stream/form-data#readme) | 4.4.1 | MIT | Copyright (c) 2017-present Nick K. |
| [formdata-polyfill](https://github.com/jimmywarting/FormData#readme) | 4.0.10 | MIT | Copyright (c) 2016 Jimmy Karl Roland Wärting |
| [forwarded](https://github.com/jshttp/forwarded#readme) | 0.2.0 | MIT | Copyright (c) 2014-2017 Douglas Christopher Wilson |
| [franc-min](https://github.com/wooorm/franc/tree/main#readme) | 6.2.0 | MIT | Author: Titus Wormer |
| [fresh](https://github.com/jshttp/fresh#readme) | 2.0.0 | MIT | Copyright (c) 2012 TJ Holowaychuk; Copyright (c) 2016-2017 Douglas Christopher Wilson |
| [function-bind](https://github.com/Raynos/function-bind) | 1.1.2 | MIT | Copyright (c) 2013 Raynos. |
| [fzf](https://fzf.netlify.app) | 0.5.2 | BSD-3-Clause | Copyright (c) 2021, Ajit |
| [gaxios](https://github.com/googleapis/google-cloud-node-core/tree/main/packages/gaxios) | 7.1.4 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [gcp-metadata](https://github.com/googleapis/google-cloud-node-core/tree/main/packages/gcp-metadata) | 8.1.2 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [gensync](https://github.com/loganfsmyth/gensync) | 1.0.0-beta.2 | MIT | Copyright 2018 Logan Smyth |
| [get-caller-file](https://github.com/stefanpenner/get-caller-file#readme) | 2.0.5 | ISC | Copyright 2018 Stefan Penner |
| [get-east-asian-width](https://github.com/sindresorhus/get-east-asian-width#readme) | 1.6.0 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [get-intrinsic](https://github.com/ljharb/get-intrinsic#readme) | 1.3.0 | MIT | Copyright (c) 2020 Jordan Harband |
| [get-nonce](https://github.com/theKashey/get-nonce) | 1.0.1 | MIT | Copyright (c) 2020 Anton Korzunov |
| [get-proto](https://github.com/ljharb/get-proto#readme) | 1.0.1 | MIT | Copyright (c) 2025 Jordan Harband |
| [glob](https://github.com/isaacs/node-glob#readme) | 14.0.3 | BlueOak-1.0.0 | Author: Isaac Z. Schlueter |
| [glob-parent](https://github.com/gulpjs/glob-parent#readme) | 5.1.2 | ISC | Copyright (c) 2015, 2019 Elan Shanker |
| [glob-to-regexp](https://github.com/fitzgen/glob-to-regexp#readme) | 0.4.1 | BSD-2-Clause | Author: Nick Fitzgerald |
| [google-auth-library](https://github.com/googleapis/google-cloud-node-core/tree/main/packages/google-auth-library-nodejs) | 10.6.2 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [google-logging-utils](https://github.com/googleapis/google-cloud-node-core/tree/main/dev-packages/logging-utils) | 1.1.3 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [googleapis-common](https://github.com/googleapis/google-cloud-node-core/tree/main/packages/nodejs-googleapis-common) | 8.0.1 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [gopd](https://github.com/ljharb/gopd#readme) | 1.2.0 | MIT | Copyright (c) 2022 Jordan Harband |
| [graceful-fs](https://github.com/isaacs/node-graceful-fs#readme) | 4.2.11 | ISC | Copyright (c) 2011-2022 Isaac Z. Schlueter, Ben Noordhuis, and Contributors |
| [gzip-size](https://github.com/sindresorhus/gzip-size#readme) | 6.0.0 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [hachure-fill](https://github.com/pshihn/hachure-fill#readme) | 0.5.2 | MIT | Copyright (c) 2023 Preet Shihn |
| [has-flag](https://github.com/sindresorhus/has-flag#readme) | 4.0.0 | MIT | Copyright (c) Sindre Sorhus (sindresorhus.com) |
| [has-symbols](https://github.com/ljharb/has-symbols#readme) | 1.1.0 | MIT | Copyright (c) 2016 Jordan Harband |
| [has-tostringtag](https://github.com/inspect-js/has-tostringtag#readme) | 1.0.2 | MIT | Copyright (c) 2021 Inspect JS |
| [hasown](https://github.com/inspect-js/hasOwn#readme) | 2.0.3 | MIT | Copyright (c) Jordan Harband and contributors |
| [hasown](https://github.com/inspect-js/hasOwn#readme) | 2.0.4 | MIT | Copyright (c) Jordan Harband and contributors |
| [hast](https://github.com/wooorm/rehype#readme) | 1.0.0 | MIT | Author: Titus Wormer |
| [hast-util-from-dom](https://github.com/syntax-tree/hast-util-from-dom#readme) | 5.0.1 | ISC | Copyright (c) Keith McKnight |
| [hast-util-from-html](https://github.com/syntax-tree/hast-util-from-html#readme) | 2.0.3 | MIT | Copyright (c) 2022 Titus Wormer |
| [hast-util-from-html-isomorphic](https://github.com/syntax-tree/hast-util-from-html-isomorphic#readme) | 2.0.0 | MIT | Copyright (c) 2023 Remco Haszing |
| [hast-util-from-parse5](https://github.com/syntax-tree/hast-util-from-parse5#readme) | 8.0.3 | MIT | Copyright (c) Titus Wormer |
| [hast-util-is-element](https://github.com/syntax-tree/hast-util-is-element#readme) | 3.0.0 | MIT | Copyright (c) 2016 Titus Wormer |
| [hast-util-parse-selector](https://github.com/syntax-tree/hast-util-parse-selector#readme) | 4.0.0 | MIT | Copyright (c) 2016 Titus Wormer |
| [hast-util-raw](https://github.com/syntax-tree/hast-util-raw#readme) | 9.1.0 | MIT | Copyright (c) Titus Wormer |
| [hast-util-sanitize](https://github.com/syntax-tree/hast-util-sanitize#readme) | 5.0.2 | MIT | Copyright (c) Titus Wormer |
| [hast-util-to-html](https://github.com/syntax-tree/hast-util-to-html#readme) | 9.0.5 | MIT | Copyright (c) Titus Wormer |
| [hast-util-to-jsx-runtime](https://github.com/syntax-tree/hast-util-to-jsx-runtime#readme) | 2.3.6 | MIT | Copyright (c) Titus Wormer |
| [hast-util-to-parse5](https://github.com/syntax-tree/hast-util-to-parse5#readme) | 8.0.1 | MIT | Copyright (c) Titus Wormer |
| [hast-util-to-text](https://github.com/syntax-tree/hast-util-to-text#readme) | 4.0.2 | MIT | Copyright (c) 2019 Titus Wormer |
| [hast-util-whitespace](https://github.com/syntax-tree/hast-util-whitespace#readme) | 3.0.0 | MIT | Copyright (c) 2016 Titus Wormer |
| [hastscript](https://github.com/syntax-tree/hastscript#readme) | 9.0.1 | MIT | Copyright (c) Titus Wormer |
| [highlight.js](https://highlightjs.org/) | 11.11.1 | BSD-3-Clause | Copyright (c) 2006, Ivan Sagalaev. |
| [html-parse-stringify](https://github.com/henrikjoreteg/html-parse-stringify) | 3.0.1 | MIT | Author: Henrik Joreteg |
| [html-url-attributes](https://github.com/rehypejs/rehype-minify/tree/main#readme) | 3.0.1 | MIT | Copyright (c) Titus Wormer |
| [html-void-elements](https://github.com/wooorm/html-void-elements#readme) | 3.0.0 | MIT | Copyright (c) 2016 Titus Wormer |
| [http-errors](https://github.com/jshttp/http-errors#readme) | 2.0.1 | MIT | Copyright (c) 2014 Jonathan Ong; Copyright (c) 2016 Douglas Christopher Wilson |
| [https-proxy-agent](https://github.com/TooTallNate/proxy-agents#readme) | 7.0.6 | MIT | Copyright (c) 2013 Nathan Rajlich |
| [humanize-ms](https://github.com/node-modules/humanize-ms#readme) | 1.2.1 | MIT | Author: dead-horse |
| [hyphenate-style-name](https://github.com/rexxars/hyphenate-style-name#readme) | 1.1.0 | BSD-3-Clause | Copyright (c) 2015, Espen Hovlandsdal |
| [i18next](https://www.i18next.com) | 24.2.3 | MIT | Copyright (c) 2025 i18next |
| [i18next-browser-languagedetector](https://github.com/i18next/i18next-browser-languageDetector) | 8.2.1 | MIT | Copyright (c) 2025 i18next |
| [i18next-http-backend](https://github.com/i18next/i18next-http-backend) | 4.0.7 | MIT | Copyright (c) 2020-present i18next |
| [iceberg-js](https://github.com/supabase/iceberg-js#readme) | 0.8.1 | MIT | Copyright (c) 2025 Supabase |
| [iconv-lite](https://github.com/pillarjs/iconv-lite) | 0.6.3 | MIT | Copyright (c) 2011 Alexander Shtuchkin |
| [iconv-lite](https://github.com/pillarjs/iconv-lite) | 0.7.2 | MIT | Copyright (c) 2011 Alexander Shtuchkin |
| [iconv-lite](https://github.com/pillarjs/iconv-lite) | 0.7.3 | MIT | Copyright (c) 2011 Alexander Shtuchkin |
| [idb](https://github.com/jakearchibald/idb#readme) | 8.0.3 | ISC | Copyright (c) 2016, Jake Archibald |
| [ieee754](https://github.com/feross/ieee754#readme) | 1.2.1 | BSD-3-Clause | Copyright 2008 Fair Oaks Labs, Inc. |
| [immediate](https://github.com/calvinmetcalf/immediate#readme) | 3.0.6 | MIT | Copyright (c) 2012 Barnesandnoble.com, llc, Donavon West, Domenic Denicola, Brian Cavalier |
| [import-meta-resolve](https://github.com/wooorm/import-meta-resolve#readme) | 4.2.0 | MIT | Copyright (c) Titus Wormer &lt;mailto:; Copyright Node.js contributors. All rights reserved.; Copyright Joyent, Inc. and other Node contributors. All rights reserved. |
| [imurmurhash](https://github.com/jensyt/imurmurhash-js) | 0.1.4 | MIT | Author: Jens Taylor |
| [inherits](https://github.com/isaacs/inherits#readme) | 2.0.4 | ISC | Copyright (c) Isaac Z. Schlueter |
| [inline-style-parser](https://github.com/remarkablemark/inline-style-parser#readme) | 0.2.7 | MIT | Copyright (c) 2012 TJ Holowaychuk |
| [internmap](https://github.com/mbostock/internmap/) | 1.0.1 | ISC | Copyright 2021 Mike Bostock |
| [internmap](https://github.com/mbostock/internmap/) | 2.0.3 | ISC | Copyright 2021 Mike Bostock |
| [ipaddr.js](https://github.com/whitequark/ipaddr.js#readme) | 1.9.1 | MIT | Copyright (C) 2011-2017 whitequark |
| [is-alphabetical](https://github.com/wooorm/is-alphabetical#readme) | 2.0.1 | MIT | Copyright (c) 2016 Titus Wormer |
| [is-alphanumerical](https://github.com/wooorm/is-alphanumerical#readme) | 2.0.1 | MIT | Copyright (c) 2016 Titus Wormer |
| [is-binary-path](https://github.com/sindresorhus/is-binary-path#readme) | 2.1.0 | MIT | Copyright (c) 2019 Sindre Sorhus (https://sindresorhus.com), Paul Miller (https://paulmillr.com) |
| [is-decimal](https://github.com/wooorm/is-decimal#readme) | 2.0.1 | MIT | Copyright (c) 2016 Titus Wormer |
| [is-extglob](https://github.com/jonschlinkert/is-extglob) | 2.1.1 | MIT | Copyright (c) 2014-2016, Jon Schlinkert |
| [is-glob](https://github.com/micromatch/is-glob) | 4.0.3 | MIT | Copyright (c) 2014-2017, Jon Schlinkert. |
| [is-hexadecimal](https://github.com/wooorm/is-hexadecimal#readme) | 2.0.1 | MIT | Copyright (c) 2016 Titus Wormer |
| [is-number](https://github.com/jonschlinkert/is-number) | 7.0.0 | MIT | Copyright (c) 2014-present, Jon Schlinkert. |
| [is-plain-obj](https://github.com/sindresorhus/is-plain-obj#readme) | 4.1.0 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [is-promise](https://github.com/then/is-promise#readme) | 4.0.0 | MIT | Copyright (c) 2014 Forbes Lindesay |
| [is-unsafe](https://github.com/NaturalIntelligence/is-unsafe#readme) | 2.0.3 | MIT | Copyright (c) 2026 Natural Intelligence |
| [isarray](https://github.com/juliangruber/isarray) | 1.0.0 | MIT | Author: Julian Gruber |
| [iso-639-2](https://github.com/wooorm/iso-639-2#readme) | 3.0.2 | MIT | Copyright (c) 2014 Titus Wormer |
| [iso-639-3](https://github.com/wooorm/iso-639-3#readme) | 3.0.1 | MIT | Copyright (c) 2014 Titus Wormer |
| [isomorphic-ws](https://github.com/heineiuo/isomorphic-ws#readme) | 5.0.0 | MIT | Copyright (c) 2018 Zejin Zhuang |
| [jest-worker](https://github.com/facebook/jest#readme) | 27.5.1 | MIT | Copyright (c) Facebook, Inc. and its affiliates. |
| [jieba-wasm](https://github.com/fengkx/jieba-wasm#readme) | 2.4.0 | MIT | Copyright (c) 2018 fengkx |
| [jose](https://github.com/panva/jose) | 5.10.0 | MIT | Copyright (c) 2018 Filip Skokan |
| [js-md5](https://github.com/emn178/js-md5) | 0.8.3 | MIT | Copyright 2014-2023 Chen, Yi-Cyuan |
| [js-tokens](https://github.com/lydell/js-tokens#readme) | 4.0.0 | MIT | Copyright (c) 2014, 2015, 2016, 2017, 2018 Simon Lydell |
| [jsesc](https://mths.be/jsesc) | 3.1.0 | MIT | Copyright Mathias Bynens &lt;https://mathiasbynens.be/> |
| [json-bigint](https://github.com/sidorares/json-bigint#readme) | 1.0.0 | MIT | Copyright (c) 2013 Andrey Sidorov |
| [json-schema](https://github.com/kriszyp/json-schema#readme) | 0.4.0 | (AFL-2.1 OR BSD-3-Clause) | Copyright (c) 2005-2015, The Dojo Foundation |
| [json-schema-traverse](https://github.com/epoberezkin/json-schema-traverse#readme) | 1.0.0 | MIT | Copyright (c) 2017 Evgeny Poberezkin |
| [json5](http://json5.org/) | 2.2.3 | MIT | Copyright (c) 2012-2018 Aseem Kishore, and [others]. |
| [jsonrepair](https://github.com/josdejong/jsonrepair#readme) | 3.14.0 | ISC | Copyright (c) 2020-2026 by Jos de Jong |
| [jsqr](https://github.com/cozmo/jsQR#readme) | 1.4.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [jszip](https://github.com/Stuk/jszip#readme) | 3.10.1 | (MIT OR GPL-3.0-or-later) | Copyright (c) 2009-2016 Stuart Knightley, David Duponchel, Franz Buchinger, António Afonso |
| [jwa](https://github.com/brianloveswords/node-jwa#readme) | 2.0.1 | MIT | Copyright (c) 2013 Brian J. Brennan |
| [jws](https://github.com/brianloveswords/node-jws#readme) | 4.0.1 | MIT | Copyright (c) 2013 Brian J. Brennan |
| [jwt-decode](https://github.com/auth0/jwt-decode#readme) | 4.0.0 | MIT | Copyright (c) 2015 Auth0, Inc. (http://auth0.com) |
| [katex](https://katex.org) | 0.18.11 | MIT | Copyright (c) 2013-2020 Khan Academy and other contributors |
| [khroma](https://github.com/fabiospampinato/khroma#readme) | 2.1.0 | MIT | Copyright (c) 2019-present Fabio Spampinato, Andrew Maney |
| [kleur](https://github.com/lukeed/kleur#readme) | 4.1.5 | MIT | Copyright (c) Luke Edwards (lukeed.com) |
| [kolorist](https://github.com/marvinhagemeister/kolorist#readme) | 1.8.0 | MIT | Copyright (c) 2020-present Marvin Hagemeister |
| [layout-base](https://github.com/iVis-at-Bilkent/layout-base#readme) | 1.0.2 | MIT | Copyright (c) 2019 iVis&#64;Bilkent |
| [layout-base](https://github.com/iVis-at-Bilkent/layout-base#readme) | 2.0.1 | MIT | Copyright (c) 2019 iVis&#64;Bilkent |
| [lie](https://github.com/calvinmetcalf/lie#readme) | 3.3.0 | MIT | Copyright (c) 2014-2018 Calvin Metcalf, Jordan Harband |
| [lightningcss](https://github.com/parcel-bundler/lightningcss#readme) | 1.32.0 | MPL-2.0 | (c) under Patent Claims infringed by Covered Software in the absence of |
| [lightningcss-win32-x64-msvc](https://github.com/parcel-bundler/lightningcss#readme) | 1.32.0 | MPL-2.0 | (c) under Patent Claims infringed by Covered Software in the absence of |
| [loader-runner](https://github.com/webpack/loader-runner#readme) | 4.3.2 | MIT | Copyright (c) Tobias Koppers &#64;sokra |
| [lodash-es](https://lodash.com/custom-builds) | 4.18.1 | MIT | Copyright OpenJS Foundation and other contributors &lt;https://openjsf.org/> |
| [lodash.sortby](https://lodash.com/) | 4.7.0 | MIT | Copyright jQuery Foundation and other contributors &lt;https://jquery.org/> |
| [long](https://github.com/dcodeIO/long.js#readme) | 5.3.2 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works |
| [longest-streak](https://github.com/wooorm/longest-streak#readme) | 3.1.0 | MIT | Copyright (c) 2015 Titus Wormer &lt;mailto: |
| [loose-envify](https://github.com/zertosh/loose-envify) | 1.4.0 | MIT | Copyright (c) 2015 Andres Suarez |
| [lop](https://github.com/mwilliamson/lop#readme) | 0.4.2 | BSD-2-Clause | Copyright (c) 2013, Michael Williamson |
| [lru-cache](https://github.com/isaacs/node-lru-cache#readme) | 11.3.6 | BlueOak-1.0.0 | Author: Isaac Z. Schlueter |
| [lru-cache](https://github.com/isaacs/node-lru-cache#readme) | 5.1.1 | ISC | Copyright (c) Isaac Z. Schlueter and Contributors |
| [lucide-react](https://lucide.dev) | 0.542.0 | ISC | Copyright (c) for portions of Lucide are held by Cole Bemis 2013-2023 as part of Feather (MIT). All other copyright (c) for Lucide are held by Lucide Contributors 2025.; Copyright (c) 2013-2023 Cole Bemis |
| [lucide-react](https://lucide.dev) | 0.562.0 | ISC | Copyright (c) for portions of Lucide are held by Cole Bemis 2013-2023 as part of Feather (MIT). All other copyright (c) for Lucide are held by Lucide Contributors 2025.; Copyright (c) 2013-2023 Cole Bemis |
| [lunr](https://lunrjs.com) | 2.3.9 | MIT | Copyright (C) 2013 by Oliver Nightingale |
| [mammoth](https://github.com/mwilliamson/mammoth.js#readme) | 1.12.0 | BSD-2-Clause | Copyright (c) 2013, Michael Williamson |
| [markdown-table](https://github.com/wooorm/markdown-table#readme) | 3.0.4 | MIT | Copyright (c) Titus Wormer |
| [marked](https://marked.js.org) | 15.0.12 | MIT | Copyright (c) 2018+, MarkedJS (https://github.com/markedjs/); Copyright (c) 2011-2018, Christopher Jeffrey (https://github.com/chjj/); Copyright © 2004, John Gruber |
| [marked](https://marked.js.org) | 16.4.2 | MIT | Copyright (c) 2018+, MarkedJS (https://github.com/markedjs/); Copyright (c) 2011-2018, Christopher Jeffrey (https://github.com/chjj/); Copyright © 2004, John Gruber |
| [marked-footnote](https://github.com/bent10/marked-extensions/tree/main/packages/footnote) | 1.4.0 | MIT | Author: Beni Arisandi |
| [marked-katex-extension](https://github.com/UziTech/marked-katex-extension#readme) | 5.1.13 | MIT | Copyright (c) 2021 &#64;markedjs |
| [matchmediaquery](https://github.com/ncochard/matchmediaquery#readme) | 0.4.2 | MIT | Copyright (c) 2017 ncochard |
| [math-intrinsics](https://github.com/es-shims/math-intrinsics#readme) | 1.1.0 | MIT | Copyright (c) 2024 ECMAScript Shims |
| [mdast-util-find-and-replace](https://github.com/syntax-tree/mdast-util-find-and-replace#readme) | 3.0.2 | MIT | Copyright (c) Titus Wormer |
| [mdast-util-from-markdown](https://github.com/syntax-tree/mdast-util-from-markdown#readme) | 2.0.3 | MIT | Copyright (c) Titus Wormer |
| [mdast-util-gfm](https://github.com/syntax-tree/mdast-util-gfm#readme) | 3.1.0 | MIT | Copyright (c) Titus Wormer |
| [mdast-util-gfm-autolink-literal](https://github.com/syntax-tree/mdast-util-gfm-autolink-literal#readme) | 2.0.1 | MIT | Copyright (c) 2020 Titus Wormer |
| [mdast-util-gfm-footnote](https://github.com/syntax-tree/mdast-util-gfm-footnote#readme) | 2.1.0 | MIT | Copyright (c) Titus Wormer |
| [mdast-util-gfm-strikethrough](https://github.com/syntax-tree/mdast-util-gfm-strikethrough#readme) | 2.0.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [mdast-util-gfm-table](https://github.com/syntax-tree/mdast-util-gfm-table#readme) | 2.0.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [mdast-util-gfm-task-list-item](https://github.com/syntax-tree/mdast-util-gfm-task-list-item#readme) | 2.0.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [mdast-util-math](https://github.com/syntax-tree/mdast-util-math#readme) | 3.0.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [mdast-util-mdx-expression](https://github.com/syntax-tree/mdast-util-mdx-expression#readme) | 2.0.1 | MIT | Copyright (c) 2020 Titus Wormer |
| [mdast-util-mdx-jsx](https://github.com/syntax-tree/mdast-util-mdx-jsx#readme) | 3.2.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [mdast-util-mdxjs-esm](https://github.com/syntax-tree/mdast-util-mdxjs-esm#readme) | 2.0.1 | MIT | Copyright (c) 2020 Titus Wormer |
| [mdast-util-phrasing](https://github.com/syntax-tree/mdast-util-phrasing#readme) | 4.1.0 | MIT | Copyright (c) 2017 Titus Wormer; Copyright (c) 2017 Victor Felder |
| [mdast-util-to-hast](https://github.com/syntax-tree/mdast-util-to-hast#readme) | 13.2.1 | MIT | Copyright (c) 2016 Titus Wormer |
| [mdast-util-to-markdown](https://github.com/syntax-tree/mdast-util-to-markdown#readme) | 2.1.2 | MIT | Copyright (c) Titus Wormer |
| [mdast-util-to-string](https://github.com/syntax-tree/mdast-util-to-string#readme) | 4.0.0 | MIT | Copyright (c) 2015 Titus Wormer |
| [media-typer](https://github.com/jshttp/media-typer#readme) | 1.1.0 | MIT | Copyright (c) 2014-2017 Douglas Christopher Wilson |
| [media-typer](https://github.com/jshttp/media-typer#readme) | 2.0.0 | MIT | Copyright (c) 2014-2017 Douglas Christopher Wilson |
| [memoize-one](https://github.com/alexreardon/memoize-one#readme) | 5.2.1 | MIT | Copyright (c) 2019 Alexander Reardon |
| [merge-descriptors](https://github.com/sindresorhus/merge-descriptors#readme) | 2.0.0 | MIT | Copyright (c) Jonathan Ong; Copyright (c) Douglas Christopher Wilson; Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [merge-stream](https://github.com/grncdr/merge-stream#readme) | 2.0.0 | MIT | Copyright (c) Stephen Sugden (stephensugden.com) |
| [mermaid](https://github.com/mermaid-js/mermaid#readme) | 11.16.1 | MIT | Copyright (c) 2014 - 2022 Knut Sveidqvist |
| [micromark](https://github.com/micromark/micromark/tree/main#readme) | 4.0.2 | MIT | Copyright (c) Titus Wormer |
| [micromark-core-commonmark](https://github.com/micromark/micromark/tree/main#readme) | 2.0.3 | MIT | Copyright (c) Titus Wormer |
| [micromark-extension-cjk-friendly](https://github.com/tats-u/markdown-cjk-friendly#readme) | 1.2.3 | MIT | Copyright (c) 2025 Tatsunori Uchino; Copyright (c) Titus Wormer |
| [micromark-extension-cjk-friendly-gfm-strikethrough](https://github.com/tats-u/markdown-cjk-friendly#readme) | 1.2.3 | MIT | Copyright (c) 2025 Tatsunori Uchino; Copyright (c) Titus Wormer |
| [micromark-extension-cjk-friendly-util](https://github.com/tats-u/markdown-cjk-friendly#readme) | 2.1.1 | MIT | Copyright (c) 2025 Tatsunori Uchino; Copyright (c) Titus Wormer |
| [micromark-extension-gfm](https://github.com/micromark/micromark-extension-gfm#readme) | 3.0.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [micromark-extension-gfm-autolink-literal](https://github.com/micromark/micromark-extension-gfm-autolink-literal#readme) | 2.1.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [micromark-extension-gfm-footnote](https://github.com/micromark/micromark-extension-gfm-footnote#readme) | 2.1.0 | MIT | Copyright (c) 2021 Titus Wormer |
| [micromark-extension-gfm-strikethrough](https://github.com/micromark/micromark-extension-gfm-strikethrough#readme) | 2.1.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [micromark-extension-gfm-table](https://github.com/micromark/micromark-extension-gfm-table#readme) | 2.1.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-extension-gfm-tagfilter](https://github.com/micromark/micromark-extension-gfm-tagfilter#readme) | 2.0.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [micromark-extension-gfm-task-list-item](https://github.com/micromark/micromark-extension-gfm-task-list-item#readme) | 2.1.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [micromark-extension-math](https://github.com/micromark/micromark-extension-math#readme) | 3.1.0 | MIT | Copyright (c) 2020 Titus Wormer |
| [micromark-factory-destination](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-factory-label](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-factory-space](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-factory-title](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-factory-whitespace](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-character](https://github.com/micromark/micromark/tree/main#readme) | 2.1.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-chunked](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-classify-character](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-combine-extensions](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-decode-numeric-character-reference](https://github.com/micromark/micromark/tree/main#readme) | 2.0.2 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-decode-string](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-encode](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-html-tag-name](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-normalize-identifier](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-resolve-all](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-sanitize-uri](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-subtokenize](https://github.com/micromark/micromark/tree/main#readme) | 2.1.0 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-symbol](https://github.com/micromark/micromark/tree/main#readme) | 2.0.1 | MIT | Copyright (c) Titus Wormer |
| [micromark-util-types](https://github.com/micromark/micromark/tree/main#readme) | 2.0.2 | MIT | Copyright (c) Titus Wormer |
| [mime-db](https://github.com/jshttp/mime-db#readme) | 1.52.0 | MIT | Copyright (c) 2014 Jonathan Ong; Copyright (c) 2015-2022 Douglas Christopher Wilson |
| [mime-db](https://github.com/jshttp/mime-db#readme) | 1.54.0 | MIT | Copyright (c) 2014 Jonathan Ong; Copyright (c) 2015-2022 Douglas Christopher Wilson |
| [mime-types](https://github.com/jshttp/mime-types#readme) | 2.1.35 | MIT | Copyright (c) 2014 Jonathan Ong; Copyright (c) 2015 Douglas Christopher Wilson |
| [mime-types](https://github.com/jshttp/mime-types#readme) | 3.0.2 | MIT | Copyright (c) 2014 Jonathan Ong; Copyright (c) 2015 Douglas Christopher Wilson |
| [miniflare](https://github.com/cloudflare/workers-sdk/tree/main/packages/miniflare#readme) | 4.20260507.1 | MIT | Author: MrBBot |
| [minimatch](https://github.com/isaacs/minimatch#readme) | 11.0.3 | BlueOak-1.0.0 | Author: Isaac Z. Schlueter |
| [minipass](https://github.com/isaacs/minipass#readme) | 7.1.3 | BlueOak-1.0.0 | Author: Isaac Z. Schlueter |
| [mkdirp](https://github.com/isaacs/node-mkdirp#readme) | 3.0.1 | MIT | Copyright (c) 2011-2023 James Halliday and Isaac Z. Schlueter |
| [mnemonist](https://github.com/yomguithereal/mnemonist#readme) | 0.38.3 | MIT | Copyright (c) 2016 Guillaume Plique (Yomguithereal) |
| [ms](https://github.com/vercel/ms#readme) | 2.1.3 | MIT | Copyright (c) 2020 Vercel, Inc. |
| [music-metadata](https://github.com/Borewit/music-metadata#readme) | 12.1.0 | MIT | Copyright © 2026 Borewit |
| [n-gram](https://github.com/words/n-gram#readme) | 2.0.2 | MIT | Copyright (c) 2014 Titus Wormer |
| [nanoid](https://github.com/ai/nanoid#readme) | 3.3.18 | MIT | Copyright 2017 Andrey Sitnik |
| [nanoid](https://github.com/ai/nanoid#readme) | 5.1.16 | MIT | Copyright 2017 Andrey Sitnik |
| [negotiator](https://github.com/jshttp/negotiator#readme) | 1.0.0 | MIT | Copyright (c) 2012-2014 Federico Romero; Copyright (c) 2012-2014 Isaac Z. Schlueter; Copyright (c) 2014-2015 Douglas Christopher Wilson |
| [neo-async](https://github.com/suguru03/neo-async) | 2.6.2 | MIT | Copyright (c) 2014-2018 Suguru Motegi |
| [next](https://nextjs.org) | 16.4.6 | MIT | Copyright (c) 2025 Vercel, Inc. |
| [node-domexception](https://github.com/jimmywarting/node-domexception#readme) | 1.0.0 | MIT | Copyright (c) 2021 Jimmy Wärting |
| [node-fetch](https://github.com/node-fetch/node-fetch) | 2.7.0 | MIT | Copyright (c) 2016 David Frank |
| [node-fetch](https://github.com/node-fetch/node-fetch) | 3.3.2 | MIT | Copyright (c) 2016 - 2020 Node Fetch Team |
| [node-releases](https://github.com/chicoxyzzy/node-releases#readme) | 2.0.54 | MIT | Copyright (c) 2017 Sergey Rubanov (https://github.com/chicoxyzzy) |
| [normalize-path](https://github.com/jonschlinkert/normalize-path) | 3.0.0 | MIT | Copyright (c) 2014-2018, Jon Schlinkert. |
| [nunjucks](https://github.com/mozilla/nunjucks#readme) | 3.2.4 | BSD-2-Clause | Copyright (c) 2012-2015, James Long |
| [object-assign](https://github.com/sindresorhus/object-assign#readme) | 4.1.1 | MIT | Copyright (c) Sindre Sorhus (sindresorhus.com) |
| [object-inspect](https://github.com/inspect-js/object-inspect) | 1.13.4 | MIT | Copyright (c) 2013 James Halliday |
| [obliterator](https://github.com/yomguithereal/obliterator#readme) | 1.6.1 | MIT | Copyright (c) 2017 Guillaume Plique (Yomguithereal) |
| [ollama](https://github.com/ollama/ollama-js) | 0.6.3 | MIT | Copyright (c) 2023 Saul |
| [on-finished](https://github.com/jshttp/on-finished#readme) | 2.4.1 | MIT | Copyright (c) 2013 Jonathan Ong; Copyright (c) 2014 Douglas Christopher Wilson |
| [once](https://github.com/isaacs/once#readme) | 1.4.0 | ISC | Copyright (c) Isaac Z. Schlueter and Contributors |
| [oniguruma-parser](https://github.com/slevithan/oniguruma-parser#readme) | 0.12.2 | MIT | Copyright (c) 2025-2026 Steven Levithan |
| [oniguruma-to-es](https://github.com/slevithan/oniguruma-to-es#readme) | 4.3.6 | MIT | Copyright (c) 2024-2026 Steven Levithan |
| [option](https://github.com/mwilliamson/node-options#readme) | 0.2.4 | BSD-2-Clause | Copyright (c) 2013, Michael Williamson |
| [overlayscrollbars](https://kingsora.github.io/OverlayScrollbars) | 2.16.0 | MIT | Author: Rene Haas \| KingSora |
| [overlayscrollbars-react](https://kingsora.github.io/OverlayScrollbars) | 0.5.6 | MIT | Author: Rene Haas \| KingSora |
| [package-manager-detector](https://github.com/antfu-collective/package-manager-detector#readme) | 1.6.0 | MIT | Copyright (c) 2020-PRESENT Anthony Fu &lt;https://github.com/antfu> |
| [pako](https://github.com/nodeca/pako) | 1.0.11 | (MIT AND Zlib) | Copyright (C) 2014-2017 by Vitaly Puzrin and Andrei Tuputcyn |
| [parse-entities](https://github.com/wooorm/parse-entities#readme) | 4.0.2 | MIT | Copyright (c) Titus Wormer &lt;mailto: |
| [parse5](https://parse5.js.org) | 7.3.0 | MIT | Copyright (c) 2013-2019 Ivan Nikulin, https://github.com/inikulin) |
| [parseurl](https://github.com/pillarjs/parseurl#readme) | 1.3.3 | MIT | Copyright (c) 2014 Jonathan Ong; Copyright (c) 2014-2017 Douglas Christopher Wilson |
| [path-data-parser](https://github.com/pshihn/path-data-parser#readme) | 0.1.0 | MIT | Copyright (c) 2020 Preet Shihn |
| [path-expression-matcher](https://github.com/NaturalIntelligence/path-expression-matcher#readme) | 1.6.2 | MIT | Copyright (c) 2024 |
| [path-is-absolute](https://github.com/sindresorhus/path-is-absolute#readme) | 1.0.1 | MIT | Copyright (c) Sindre Sorhus (sindresorhus.com) |
| [path-scurry](https://github.com/isaacs/path-scurry#readme) | 3.0.0 | BlueOak-1.0.0 | Author: Isaac Z. Schlueter |
| [path-to-regexp](https://github.com/pillarjs/path-to-regexp#readme) | 6.3.0 | MIT | Copyright (c) 2014 Blake Embrey |
| [path-to-regexp](https://github.com/pillarjs/path-to-regexp#readme) | 8.4.2 | MIT | Copyright (c) 2014 Blake Embrey |
| [pathe](https://github.com/unjs/pathe#readme) | 2.0.3 | MIT | Copyright (c) Pooya Parsa - Daniel Roe; Copyright Joyent, Inc. and other Node contributors.; Copyright (c) 2023-present Fabio Spampinato |
| [picocolors](https://github.com/alexeyraspopov/picocolors#readme) | 1.1.1 | ISC | Copyright (c) 2021-2024 Oleksii Raspopov, Kostiantyn Denysov, Anton Verinov |
| [picomatch](https://github.com/micromatch/picomatch) | 4.0.4 | MIT | Copyright (c) 2017-present, Jon Schlinkert. |
| [playwright](https://playwright.dev) | 1.60.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation |
| [playwright-core](https://playwright.dev) | 1.60.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright (c) Microsoft Corporation |
| [points-on-curve](https://github.com/pshihn/bezier-points#readme) | 0.2.0 | MIT | Copyright (c) 2020 Preet Shihn |
| [points-on-path](https://github.com/pshihn/points-on-path#readme) | 0.2.1 | MIT | Copyright (c) 2020 Preet |
| [postal-mime](https://postal-mime.postalsys.com) | 2.7.4 | MIT-0 | Copyright (c) 2021-2025 Andris Reinman |
| [postcss](https://postcss.org/) | 8.5.25 | MIT | Copyright 2013 Andrey Sitnik |
| [posthog-js](https://posthog.com/docs/libraries/js) | 1.373.2 | MIT | Copyright 2020 Posthog / Hiberly, Inc.; Copyright 2015 Mixpanel, Inc.; (c) You must retain, in the Source form of any Derivative Works; Copyright (c) 2012 Functional Software, Inc. dba Sentry; Copyright (c) Meta Platforms, Inc. and affiliates.; Copyright (c) 2015-present 650 Industries, Inc. (aka Expo) |
| [preact](https://preactjs.com) | 10.29.1 | MIT | Copyright (c) 2015-present Jason Miller |
| [pretty-bytes](https://github.com/sindresorhus/pretty-bytes#readme) | 6.1.1 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [process-nextick-args](https://github.com/calvinmetcalf/process-nextick-args) | 2.0.1 | MIT | Copyright (c) 2015 Calvin Metcalf |
| [prop-types](https://facebook.github.io/react/) | 15.8.1 | MIT | Copyright (c) 2013-present, Facebook, Inc. |
| [property-information](https://github.com/wooorm/property-information#readme) | 7.1.0 | MIT | Copyright (c) Titus Wormer &lt;mailto: |
| [protobufjs](https://protobufjs.github.io/protobuf.js/) | 7.6.5 | BSD-3-Clause | Copyright (c) 2016, Daniel Wirtz  All rights reserved. |
| [proxy-addr](https://github.com/jshttp/proxy-addr#readme) | 2.0.8 | MIT | Copyright (c) 2014-2016 Douglas Christopher Wilson |
| [punycode](https://mths.be/punycode) | 2.3.1 | MIT | Copyright Mathias Bynens &lt;https://mathiasbynens.be/> |
| [qs](https://github.com/ljharb/qs) | 6.17.1 | BSD-3-Clause | Copyright (c) 2014, Nathan LaFreniere and other [contributors](https://github.com/ljharb/qs/graphs/contributors) |
| [query-selector-shadow-dom](https://github.com/webdriverio/query-selector-shadow-dom#readme) | 1.0.1 | MIT | Copyright (c) 2020 George Griffiths |
| [range-parser](https://github.com/jshttp/range-parser#readme) | 1.2.1 | MIT | Copyright (c) 2012-2014 TJ Holowaychuk; Copyright (c) 2015-2016 Douglas Christopher Wilson |
| [raw-body](https://github.com/stream-utils/raw-body#readme) | 3.0.2 | MIT | Copyright (c) 2013-2014 Jonathan Ong; Copyright (c) 2014-2022 Douglas Christopher Wilson |
| [react](https://react.dev/) | 18.3.1 | MIT | Copyright (c) Facebook, Inc. and its affiliates. |
| [react](https://react.dev/) | 19.2.9 | MIT | Copyright (c) Meta Platforms, Inc. and affiliates. |
| [react-colorful](https://omgovich.github.io/react-colorful) | 5.8.0 | MIT | Copyright (c) 2020-present Vlad Shilov |
| [react-dom](https://react.dev/) | 18.3.1 | MIT | Copyright (c) Facebook, Inc. and its affiliates. |
| [react-dom](https://react.dev/) | 19.2.9 | MIT | Copyright (c) Meta Platforms, Inc. and affiliates. |
| [react-i18next](https://github.com/i18next/react-i18next) | 15.7.4 | MIT | Copyright (c) 2025 i18next |
| [react-icons](https://github.com/react-icons/react-icons#readme) | 5.6.0 | MIT | Copyright 2018 kamijin_fanta |
| [react-is](https://reactjs.org/) | 16.13.1 | MIT | Copyright (c) Facebook, Inc. and its affiliates. |
| [react-markdown](https://github.com/remarkjs/react-markdown#readme) | 10.1.0 | MIT | Copyright (c) Espen Hovlandsdal |
| [react-remove-scroll](https://github.com/theKashey/react-remove-scroll#readme) | 2.7.2 | MIT | Copyright (c) 2017 Anton Korzunov |
| [react-remove-scroll-bar](https://github.com/theKashey/react-remove-scroll-bar#readme) | 2.3.8 | MIT | Author: Anton Korzunov |
| [react-responsive](http://github.com/yocontra/react-responsive) | 10.0.1 | MIT | Copyright (c) 2024 Contra |
| [react-style-singleton](https://github.com/theKashey/react-style-singleton#readme) | 2.2.3 | MIT | Copyright (c) 2017 Anton Korzunov |
| [react-textarea-autosize](https://github.com/Andarist/react-textarea-autosize#readme) | 8.5.9 | MIT | Copyright (c) 2013 Andrey Popp |
| [react-virtuoso](https://virtuoso.dev/) | 4.18.7 | MIT | Copyright (c) 2020 Petyo Ivanov |
| [react-window](http://react-window.now.sh/) | 1.8.11 | MIT | Copyright (c) 2018 Brian Vaughn |
| [readable-stream](https://github.com/nodejs/readable-stream#readme) | 2.3.8 | MIT | Copyright Node.js contributors. All rights reserved.; Copyright Joyent, Inc. and other Node contributors. All rights reserved. |
| [readdirp](https://github.com/paulmillr/readdirp) | 3.6.0 | MIT | Copyright (c) 2012-2019 Thorsten Lorenz, Paul Miller (https://paulmillr.com) |
| [regex](https://github.com/slevithan/regex#readme) | 6.1.0 | MIT | Copyright (c) 2025 Steven Levithan |
| [regex-recursion](https://github.com/slevithan/regex-recursion#readme) | 6.0.2 | MIT | Copyright (c) 2025 Steven Levithan |
| [regex-utilities](https://github.com/slevithan/regex-utilities#readme) | 2.3.0 | MIT | Copyright (c) 2024 Steven Levithan |
| [rehype-harden](https://github.com/vercel-labs/markdown-sanitizers#readme) | 1.1.8 | MIT | Copyright (c) 2025 Vercel Inc. |
| [rehype-katex](https://github.com/remarkjs/remark-math/tree/main#readme) | 7.0.1 | MIT | Author: Junyoung Choi |
| [rehype-raw](https://github.com/rehypejs/rehype-raw#readme) | 7.0.0 | MIT | Copyright (c) 2016 Titus Wormer |
| [rehype-sanitize](https://github.com/rehypejs/rehype-sanitize#readme) | 6.0.0 | MIT | Copyright (c) 2016 Titus Wormer |
| [remark-cjk-friendly](https://github.com/tats-u/markdown-cjk-friendly#readme) | 1.2.3 | MIT | Copyright (c) 2025 Tatsunori Uchino; Copyright (c) Titus Wormer |
| [remark-cjk-friendly-gfm-strikethrough](https://github.com/tats-u/markdown-cjk-friendly#readme) | 1.2.3 | MIT | Copyright (c) 2025 Tatsunori Uchino; Copyright (c) Titus Wormer |
| [remark-gfm](https://github.com/remarkjs/remark-gfm#readme) | 4.0.1 | MIT | Copyright (c) Titus Wormer |
| [remark-math](https://github.com/remarkjs/remark-math/tree/main#readme) | 6.0.0 | MIT | Author: Junyoung Choi |
| [remark-parse](https://remark.js.org) | 11.0.0 | MIT | Copyright (c) 2014 Titus Wormer |
| [remark-rehype](https://github.com/remarkjs/remark-rehype#readme) | 11.1.2 | MIT | Copyright (c) Titus Wormer |
| [remark-stringify](https://remark.js.org) | 11.0.0 | MIT | Copyright (c) 2014 Titus Wormer |
| [remend](https://streamdown.ai/docs/termination) | 1.0.1 | Apache-2.0 | Copyright 2023 Vercel, Inc. |
| [require-from-string](https://github.com/floatdrop/require-from-string#readme) | 2.0.2 | MIT | Copyright (c) Vsevolod Strukchinsky (github.com/floatdrop) |
| [robust-predicates](https://github.com/mourner/robust-predicates#readme) | 3.0.3 | Unlicense | Author: Vladimir Agafonkin |
| [roughjs](https://roughjs.com) | 4.6.6 | MIT | Copyright (c) 2019 Preet Shihn |
| [router](https://github.com/pillarjs/router#readme) | 2.2.0 | MIT | Copyright (c) 2013 Roman Shtylman; Copyright (c) 2014-2022 Douglas Christopher Wilson |
| [rw](https://github.com/mbostock/rw) | 1.3.3 | BSD-3-Clause | Copyright (c) 2014-2016, Michael Bostock |
| [safe-buffer](https://github.com/feross/safe-buffer) | 5.1.2 | MIT | Copyright (c) Feross Aboukhadijeh |
| [safe-buffer](https://github.com/feross/safe-buffer) | 5.2.1 | MIT | Copyright (c) Feross Aboukhadijeh |
| [safer-buffer](https://github.com/ChALkeR/safer-buffer#readme) | 2.1.2 | MIT | Copyright (c) 2018 Nikita Skovoroda |
| [scheduler](https://react.dev/) | 0.23.2 | MIT | Copyright (c) Facebook, Inc. and its affiliates. |
| [scheduler](https://react.dev/) | 0.27.0 | MIT | Copyright (c) Meta Platforms, Inc. and affiliates. |
| [schema-utils](https://github.com/webpack/schema-utils) | 4.3.3 | MIT | Copyright JS Foundation and other contributors |
| [secure-json-parse](https://github.com/fastify/secure-json-parse#readme) | 4.1.0 | BSD-3-Clause | Copyright (c) 2019, Sideway Inc, and project contributors; Copyright (c) 2019-present The Fastify team |
| [semver](https://github.com/npm/node-semver#readme) | 6.3.1 | ISC | Copyright (c) Isaac Z. Schlueter and Contributors |
| [semver](https://github.com/npm/node-semver#readme) | 7.7.4 | ISC | Copyright (c) Isaac Z. Schlueter and Contributors |
| [semver](https://github.com/npm/node-semver#readme) | 7.8.0 | ISC | Copyright (c) Isaac Z. Schlueter and Contributors |
| [semver](https://github.com/npm/node-semver#readme) | 7.8.5 | ISC | Copyright (c) Isaac Z. Schlueter and Contributors |
| [send](https://github.com/pillarjs/send#readme) | 1.2.1 | MIT | Copyright (c) 2012 TJ Holowaychuk; Copyright (c) 2014-2022 Douglas Christopher Wilson |
| [serve-static](https://github.com/expressjs/serve-static#readme) | 2.2.1 | MIT | Copyright (c) 2010 Sencha Inc.; Copyright (c) 2011 LearnBoost; Copyright (c) 2011 TJ Holowaychuk; Copyright (c) 2014-2016 Douglas Christopher Wilson |
| [serwist](https://serwist.pages.dev) | 9.5.11 | MIT | Copyright (c) 2018-2023 Google LLC, 2019-2023 ShadowWalker https://weiw.io, 2020-2023 Anthony Fu &lt;https://github.com/antfu>, 2023-PRESENT Serwist |
| [setimmediate](https://github.com/YuzuJS/setImmediate#readme) | 1.0.5 | MIT | Copyright (c) 2012 Barnesandnoble.com, llc, Donavon West, and Domenic Denicola |
| [setprototypeof](https://github.com/wesleytodd/setprototypeof) | 1.2.0 | ISC | Copyright (c) 2015, Wes Todd |
| [shallow-equal](https://github.com/moroshko/shallow-equal#readme) | 3.1.0 | MIT | Copyright © 2023 Misha Moroshko and Philip Su |
| [sharp](https://sharp.pixelplumbing.com) | 0.35.5 | Apache-2.0 | Author: Lovell Fuller |
| [shiki](https://github.com/shikijs/shiki#readme) | 3.23.0 | MIT | Copyright (c) 2021 Pine Wu; Copyright (c) 2023 Anthony Fu &lt;https://github.com/antfu> |
| [side-channel](https://github.com/ljharb/side-channel#readme) | 1.1.1 | MIT | Copyright (c) 2019 Jordan Harband |
| [side-channel-list](https://github.com/ljharb/side-channel-list#readme) | 1.0.1 | MIT | Copyright (c) 2024 Jordan Harband |
| [side-channel-map](https://github.com/ljharb/side-channel-map#readme) | 1.0.1 | MIT | Copyright (c) 2024 Jordan Harband |
| [side-channel-weakmap](https://github.com/ljharb/side-channel-weakmap#readme) | 1.0.2 | MIT | Copyright (c) 2019 Jordan Harband |
| [signal-exit](https://github.com/tapjs/signal-exit#readme) | 4.1.0 | ISC | Copyright (c) 2015-2023 Benjamin Coe, Isaac Z. Schlueter, and Contributors |
| [source-map](https://github.com/mozilla/source-map) | 0.6.1 | BSD-3-Clause | Copyright (c) 2009-2011, Mozilla Foundation and contributors |
| [source-map](https://github.com/mozilla/source-map) | 0.8.0-beta.0 | BSD-3-Clause | Copyright (c) 2009-2011, Mozilla Foundation and contributors |
| [source-map-js](https://github.com/7rulnik/source-map-js) | 1.2.2 | BSD-3-Clause | Copyright (c) 2009-2011, Mozilla Foundation and contributors |
| [source-map-support](https://github.com/evanw/node-source-map-support#readme) | 0.5.21 | MIT | Copyright (c) 2014 Evan Wallace |
| [space-separated-tokens](https://github.com/wooorm/space-separated-tokens#readme) | 2.0.2 | MIT | Copyright (c) 2016 Titus Wormer |
| [sprintf-js](https://github.com/alexei/sprintf.js#readme) | 1.0.3 | BSD-3-Clause | Copyright (c) 2007-2014, Alexandru Marasteanu &lt;hello [at) alexei (dot] ro> |
| [statuses](https://github.com/jshttp/statuses#readme) | 2.0.2 | MIT | Copyright (c) 2014 Jonathan Ong; Copyright (c) 2016 Douglas Christopher Wilson |
| [streamdown](https://streamdown.ai) | 1.6.11 | Apache-2.0 | Copyright 2023 Vercel, Inc. |
| [string-width](https://github.com/sindresorhus/string-width#readme) | 7.2.0 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [string-width](https://github.com/sindresorhus/string-width#readme) | 8.2.1 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [string_decoder](https://github.com/nodejs/string_decoder) | 1.1.1 | MIT | Copyright Node.js contributors. All rights reserved.; Copyright Joyent, Inc. and other Node contributors. All rights reserved. |
| [stringify-entities](https://github.com/wooorm/stringify-entities#readme) | 4.0.4 | MIT | Copyright (c) 2015 Titus Wormer &lt;mailto: |
| [strip-ansi](https://github.com/chalk/strip-ansi#readme) | 6.0.1 | MIT | Copyright (c) Sindre Sorhus (sindresorhus.com) |
| [strip-ansi](https://github.com/chalk/strip-ansi#readme) | 7.2.0 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [stripe](https://github.com/stripe/stripe-node) | 22.1.1 | MIT | Copyright (C) 2011 Ask Bjørn Hansen; Copyright (C) 2013 Stripe, Inc. (https://stripe.com) |
| [strnum](https://github.com/NaturalIntelligence/strnum#readme) | 2.5.1 | MIT | Copyright (c) 2021 Natural Intelligence |
| [strtok3](https://github.com/Borewit/strtok3#readme) | 10.3.5 | MIT | Copyright © 2026 Borewit |
| [style-to-js](https://github.com/remarkablemark/style-to-js#readme) | 1.1.21 | MIT | Copyright (c) 2020 Menglin "Mark" Xu |
| [style-to-object](https://github.com/remarkablemark/style-to-object#readme) | 1.0.14 | MIT | Copyright (c) 2017 Menglin "Mark" Xu |
| [styled-jsx](https://github.com/vercel/styled-jsx#readme) | 5.1.6 | MIT | Copyright (c) 2016-present Vercel, Inc. |
| [styled-jsx](https://github.com/vercel/styled-jsx#readme) | 5.1.7 | MIT | Copyright (c) 2016-present Vercel, Inc. |
| [stylis](https://github.com/thysultan/stylis.js) | 4.4.0 | MIT | Copyright (c) 2016-present Sultan Tarimo |
| [supports-color](https://github.com/chalk/supports-color#readme) | 10.2.2 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [supports-color](https://github.com/chalk/supports-color#readme) | 8.1.1 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [swr](https://swr.vercel.app) | 2.4.1 | MIT | Copyright (c) 2023 Vercel, Inc. |
| [tagged-tag](https://github.com/sindresorhus/tagged-tag#readme) | 1.0.0 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [tailwind-merge](https://github.com/dcastil/tailwind-merge) | 3.6.0 | MIT | Copyright (c) 2021 Dany Castillo |
| [tapable](https://github.com/webpack/tapable) | 2.3.3 | MIT | Copyright JS Foundation and other contributors |
| [tauri-plugin-device-info-api](https://edisdev.github.io/tauri-plugin-device-info) | 1.0.1 | MIT | Copyright (c) 2024 Hatice Edis |
| [terser](https://terser.org) | 5.36.0 | BSD-2-Clause | Copyright 2012-2018 (c) Mihai Bazon |
| [terser](https://terser.org) | 5.47.1 | BSD-2-Clause | Copyright 2012-2018 (c) Mihai Bazon |
| [terser-webpack-plugin](https://github.com/webpack/minimizer-webpack-plugin) | 5.6.0 | MIT | Copyright JS Foundation and other contributors |
| [throttleit](https://github.com/sindresorhus/throttleit#readme) | 2.1.0 | MIT | Copyright (c) TJ Holowaychuk; Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [tinycolor2](https://github.com/bgrins/TinyColor#readme) | 1.6.0 | MIT | Copyright (c), Brian Grinstead, http://briangrinstead.com |
| [tinyexec](https://github.com/tinylibs/tinyexec#readme) | 1.1.2 | MIT | Copyright (c) 2024 Tinylibs |
| [to-regex-range](https://github.com/micromatch/to-regex-range) | 5.0.1 | MIT | Copyright (c) 2015-present, Jon Schlinkert. |
| [toidentifier](https://github.com/component/toidentifier#readme) | 1.0.1 | MIT | Copyright (c) 2016 Douglas Christopher Wilson |
| [token-types](https://github.com/Borewit/token-types#readme) | 6.1.2 | MIT | Copyright © 2026 Borewit |
| [tr46](https://github.com/Sebmaster/tr46.js#readme) | 0.0.3 | MIT | Author: Sebastian Mayr |
| [tr46](https://github.com/Sebmaster/tr46.js#readme) | 1.0.1 | MIT | Copyright (c) 2016 Sebastian Mayr |
| [trigram-utils](https://github.com/wooorm/trigram-utils#readme) | 2.0.1 | MIT | Copyright (c) 2014 Titus Wormer |
| [trim-lines](https://github.com/wooorm/trim-lines#readme) | 3.0.1 | MIT | Copyright (c) 2015 Titus Wormer &lt;mailto: |
| [trough](https://github.com/wooorm/trough#readme) | 2.2.0 | MIT | Copyright (c) 2016 Titus Wormer |
| [ts-dedent](https://github.com/tamino-martinius/node-ts-dedent#readme) | 2.2.0 | MIT | Copyright (c) 2018 Tamino Martinius |
| [ts-tqdm](https://github.com/delarco/ts-tqdm) | 0.8.6 | MIT | Copyright (c) 2023 Leandro Del'Arco |
| [tslib](https://www.typescriptlang.org/) | 2.8.1 | 0BSD | Copyright (c) Microsoft Corporation. |
| [type-fest](https://github.com/sindresorhus/type-fest#readme) | 5.6.0 | (MIT OR CC0-1.0) | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [type-is](https://github.com/jshttp/type-is#readme) | 2.1.0 | MIT | Copyright (c) 2014 Jonathan Ong; Copyright (c) 2014-2015 Douglas Christopher Wilson |
| [typescript](https://www.typescriptlang.org/) | 7.0.2 | Apache-2.0 | Copyright (c) 1991-2017 Unicode, Inc. All rights reserved.; Copyright © 2018 WHATWG (Apple, Google, Mozilla, Microsoft). This work is licensed under a Creative Commons Attribution 4.0 International License: Attribution 4.0 International; Copyright (c) 2018 The Khronos Group Inc.; Copyright (c) 2019, Jeff Wendling; Copyright (c) 2012-2014, Yann Collet; Copyright 2010 The Go Authors |
| [uint8array-extras](https://github.com/sindresorhus/uint8array-extras#readme) | 1.6.0 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [underscore](https://underscorejs.org) | 1.13.8 | MIT | Copyright (c) 2009-2022 Jeremy Ashkenas, Julian Gonggrijp, and DocumentCloud and Investigative Reporters & Editors |
| [undici](https://undici.nodejs.org) | 7.30.1 | MIT | Copyright (c) Matteo Collina and Undici contributors |
| [undici-types](https://undici.nodejs.org) | 5.26.5 | MIT |  |
| [undici-types](https://undici.nodejs.org) | 6.21.0 | MIT | Copyright (c) Matteo Collina and Undici contributors |
| [unenv](https://github.com/unjs/unenv#readme) | 2.0.0-rc.24 | MIT | Copyright (c) Pooya Parsa |
| [unified](https://unifiedjs.com) | 11.0.5 | MIT | Copyright (c) 2015 Titus Wormer |
| [unist-util-find-after](https://github.com/syntax-tree/unist-util-find-after#readme) | 5.0.0 | MIT | Copyright (c) 2015 Titus Wormer |
| [unist-util-is](https://github.com/syntax-tree/unist-util-is#readme) | 6.0.1 | MIT | Copyright (c) 2015 Titus Wormer |
| [unist-util-position](https://github.com/syntax-tree/unist-util-position#readme) | 5.0.0 | MIT | Copyright (c) 2015 Titus Wormer |
| [unist-util-remove-position](https://github.com/syntax-tree/unist-util-remove-position#readme) | 5.0.0 | MIT | Copyright (c) 2016 Titus Wormer |
| [unist-util-stringify-position](https://github.com/syntax-tree/unist-util-stringify-position#readme) | 4.0.0 | MIT | Copyright (c) 2016 Titus Wormer |
| [unist-util-visit](https://github.com/syntax-tree/unist-util-visit#readme) | 5.1.0 | MIT | Copyright (c) 2015 Titus Wormer |
| [unist-util-visit-parents](https://github.com/syntax-tree/unist-util-visit-parents#readme) | 6.0.2 | MIT | Copyright (c) 2016 Titus Wormer |
| [unpipe](https://github.com/stream-utils/unpipe#readme) | 1.0.0 | MIT | Copyright (c) 2015 Douglas Christopher Wilson |
| [update-browserslist-db](https://github.com/browserslist/update-db#readme) | 1.3.2 | MIT | Copyright 2022 Andrey Sitnik and other contributors |
| [uqr](https://github.com/unjs/uqr#readme) | 0.1.3 | MIT | Copyright (c) Project Nayuki; Copyright (c) 2023 Anthony Fu &lt;https://github.com/antfu> |
| [url-template](https://github.com/bramstein/url-template#readme) | 2.0.8 | BSD | Copyright (c) 2012-2014, Bram Stein |
| [urlpattern-polyfill](https://github.com/kenchris/urlpattern-polyfill#readme) | 10.1.0 | MIT | Copyright 2020 Intel Corporation |
| [use-callback-ref](https://github.com/theKashey/use-callback-ref#readme) | 1.3.3 | MIT | Copyright (c) 2017 Anton Korzunov |
| [use-composed-ref](https://github.com/Andarist/use-composed-ref#readme) | 1.4.0 | MIT |  |
| [use-isomorphic-layout-effect](https://github.com/Andarist/use-isomorphic-layout-effect#readme) | 1.2.1 | MIT | Copyright (c) Mateusz Burzyński |
| [use-latest](https://github.com/Andarist/use-latest#readme) | 1.3.0 | MIT | Copyright (c) Andarist |
| [use-sidecar](https://github.com/theKashey/use-sidecar) | 1.1.3 | MIT | Copyright (c) 2017 Anton Korzunov |
| [use-sync-external-store](https://github.com/facebook/react#readme) | 1.6.0 | MIT | Copyright (c) Meta Platforms, Inc. and affiliates. |
| [util-deprecate](https://github.com/TooTallNate/util-deprecate) | 1.0.2 | MIT | Copyright (c) 2014 Nathan Rajlich |
| [uuid](https://github.com/uuidjs/uuid#readme) | 14.0.0 | MIT | Copyright (c) 2010-2020 Robert Kieffer and other contributors |
| [vary](https://github.com/jshttp/vary#readme) | 1.1.2 | MIT | Copyright (c) 2014-2017 Douglas Christopher Wilson |
| [vfile](https://github.com/vfile/vfile#readme) | 6.0.3 | MIT | Copyright (c) 2015 Titus Wormer |
| [vfile-location](https://github.com/vfile/vfile-location#readme) | 5.0.3 | MIT | Copyright (c) 2016 Titus Wormer |
| [vfile-message](https://github.com/vfile/vfile-message#readme) | 4.0.3 | MIT | Copyright (c) Titus Wormer |
| [virtua](https://github.com/inokawa/virtua#readme) | 0.49.1 | MIT | Copyright (c) 2022 inokawa |
| [void-elements](https://github.com/jadejs/void-elements) | 3.1.0 | MIT | Copyright (c) 2014 hemanth |
| [watchpack](https://github.com/webpack/watchpack) | 2.5.1 | MIT | Copyright JS Foundation and other contributors |
| [web-namespaces](https://github.com/wooorm/web-namespaces#readme) | 2.0.1 | MIT | Copyright (c) 2016 Titus Wormer |
| [web-streams-polyfill](https://github.com/MattiasBuelens/web-streams-polyfill#readme) | 3.3.3 | MIT | Copyright (c) 2024 Mattias Buelens; Copyright (c) 2016 Diwank Singh Tomer |
| [web-streams-polyfill](https://github.com/MattiasBuelens/web-streams-polyfill#readme) | 4.0.0-beta.3 | MIT | Copyright (c) 2021 Mattias Buelens; Copyright (c) 2016 Diwank Singh Tomer |
| [web-vitals](https://github.com/GoogleChrome/web-vitals#readme) | 5.2.0 | Apache-2.0 | (c) You must retain, in the Source form of any Derivative Works; Copyright 2020 Google LLC |
| [webidl-conversions](https://github.com/jsdom/webidl-conversions#readme) | 3.0.1 | BSD-2-Clause | Copyright (c) 2014, Domenic Denicola |
| [webidl-conversions](https://github.com/jsdom/webidl-conversions#readme) | 4.0.2 | BSD-2-Clause | Copyright (c) 2014, Domenic Denicola |
| [webpack](https://github.com/webpack/webpack) | 5.106.2 | MIT | Copyright JS Foundation and other contributors |
| [webpack-sources](https://github.com/webpack/webpack-sources#readme) | 3.4.1 | MIT | Copyright (c) 2017 JS Foundation and other contributors |
| [whatwg-fetch](https://github.com/github/fetch#readme) | 3.6.20 | MIT | Copyright (c) 2014-2023 GitHub, Inc. |
| [whatwg-url](https://github.com/jsdom/whatwg-url#readme) | 5.0.0 | MIT | Copyright (c) 2015–2016 Sebastian Mayr |
| [whatwg-url](https://github.com/jsdom/whatwg-url#readme) | 7.1.0 | MIT | Copyright (c) 2015–2016 Sebastian Mayr |
| [win-guid](https://github.com/Borewit/win-guid#readme) | 0.2.1 | MIT | Copyright © 2026 Borewit |
| [workerd](https://github.com/cloudflare/workerd#readme) | 1.20260507.1 | Apache-2.0 |  |
| [wrangler](https://github.com/cloudflare/workers-sdk#readme) | 4.90.0 | MIT OR Apache-2.0 | Author: |
| [wrap-ansi](https://github.com/chalk/wrap-ansi#readme) | 9.0.2 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [wrappy](https://github.com/npm/wrappy) | 1.0.2 | ISC | Copyright (c) Isaac Z. Schlueter and Contributors |
| [write-file-atomic](https://github.com/npm/write-file-atomic) | 5.0.1 | ISC | Copyright (c) 2015, Rebecca Turner |
| [ws](https://github.com/websockets/ws) | 8.21.0 | MIT | Copyright (c) 2011 Einar Otto Stangvik; Copyright (c) 2013 Arnout Kazemier and contributors; Copyright (c) 2016 Luigi Pinca and contributors |
| [xml-naming](https://github.com/NaturalIntelligence/xml-naming#readme) | 0.3.0 | MIT | Copyright (c) 2026 Natural Intelligence |
| [xmlbuilder](http://github.com/oozcitak/xmlbuilder-js) | 10.1.1 | MIT | Copyright (c) 2013 Ozgur Ozcitak |
| [y18n](https://github.com/yargs/y18n) | 5.0.8 | ISC | Copyright (c) 2015, Contributors |
| [yallist](https://github.com/isaacs/yallist#readme) | 3.1.1 | ISC | Copyright (c) Isaac Z. Schlueter and Contributors |
| [yaml](https://eemeli.org/yaml/) | 2.9.1 | ISC | Copyright Eemeli Aro |
| [yargs](https://yargs.js.org/) | 18.2.0 | MIT | Copyright 2010 James Halliday; Modified work Copyright 2014 Contributors |
| [yargs-parser](https://github.com/yargs/yargs-parser#readme) | 22.0.0 | ISC | Copyright (c) 2016, Contributors |
| [yocto-spinner](https://github.com/sindresorhus/yocto-spinner#readme) | 1.2.2 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [yoctocolors](https://github.com/sindresorhus/yoctocolors#readme) | 2.1.2 | MIT | Copyright (c) Sindre Sorhus (https://sindresorhus.com) |
| [youch](https://github.com/poppinss/youch#readme) | 4.1.0-beta.10 | MIT | Copyright (c) 2023 |
| [youch-core](https://github.com/poppinss/youch-core#readme) | 0.3.3 | MIT | Copyright (c) 2024 |
| [zod](https://zod.dev) | 4.6.7 | MIT | Copyright (c) 2025 Colin McDonnell |
| [zustand](https://github.com/pmndrs/zustand) | 5.0.10 | MIT | Copyright (c) 2019 Paul Henschel |
| [zwitch](https://github.com/wooorm/zwitch#readme) | 2.0.4 | MIT | Copyright (c) 2016 Titus Wormer |

## Android libraries (95)

Only in the Android app.

| Library | Version | Licence |
|---|---|---|
| androidx.activity:activity | 1.10.1 | Apache-2.0 |
| androidx.activity:activity-ktx | 1.10.1 | Apache-2.0 |
| androidx.annotation:annotation | 1.9.1 | Apache-2.0 |
| androidx.annotation:annotation-experimental | 1.4.1 | Apache-2.0 |
| androidx.annotation:annotation-jvm | 1.9.1 | Apache-2.0 |
| androidx.appcompat:appcompat | 1.7.1 | Apache-2.0 |
| androidx.appcompat:appcompat-resources | 1.7.1 | Apache-2.0 |
| androidx.arch.core:core-common | 2.2.0 | Apache-2.0 |
| androidx.arch.core:core-runtime | 2.2.0 | Apache-2.0 |
| androidx.biometric:biometric | 1.1.0 | Apache-2.0 |
| androidx.browser:browser | 1.8.0 | Apache-2.0 |
| androidx.cardview:cardview | 1.0.0 | Apache-2.0 |
| androidx.collection:collection | 1.4.2 | Apache-2.0 |
| androidx.collection:collection-jvm | 1.4.2 | Apache-2.0 |
| androidx.concurrent:concurrent-futures | 1.1.0 | Apache-2.0 |
| androidx.constraintlayout:constraintlayout | 2.1.0 | Apache-2.0 |
| androidx.constraintlayout:constraintlayout-core | 1.0.0 | Apache-2.0 |
| androidx.coordinatorlayout:coordinatorlayout | 1.1.0 | Apache-2.0 |
| androidx.core:core | 1.13.1 | Apache-2.0 |
| androidx.core:core-ktx | 1.13.1 | Apache-2.0 |
| androidx.core:core-viewtree | 1.0.0 | Apache-2.0 |
| androidx.cursoradapter:cursoradapter | 1.0.0 | Apache-2.0 |
| androidx.customview:customview | 1.1.0 | Apache-2.0 |
| androidx.drawerlayout:drawerlayout | 1.1.1 | Apache-2.0 |
| androidx.dynamicanimation:dynamicanimation | 1.1.0 | Apache-2.0 |
| androidx.emoji2:emoji2 | 1.3.0 | Apache-2.0 |
| androidx.emoji2:emoji2-views-helper | 1.3.0 | Apache-2.0 |
| androidx.exifinterface:exifinterface | 1.3.6 | Apache-2.0 |
| androidx.fragment:fragment | 1.5.4 | Apache-2.0 |
| androidx.graphics:graphics-shapes | 1.0.1 | Apache-2.0 |
| androidx.graphics:graphics-shapes-android | 1.0.1 | Apache-2.0 |
| androidx.interpolator:interpolator | 1.0.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-common | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-common-jvm | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-livedata | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-livedata-core | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-livedata-core-ktx | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-process | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-runtime | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-runtime-android | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-runtime-ktx | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-runtime-ktx-android | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-viewmodel | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-viewmodel-android | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-viewmodel-ktx | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-viewmodel-savedstate | 2.10.0 | Apache-2.0 |
| androidx.lifecycle:lifecycle-viewmodel-savedstate-android | 2.10.0 | Apache-2.0 |
| androidx.loader:loader | 1.0.0 | Apache-2.0 |
| androidx.media3:media3-common | 1.3.1 | Apache-2.0 |
| androidx.media3:media3-container | 1.3.1 | Apache-2.0 |
| androidx.media3:media3-database | 1.3.1 | Apache-2.0 |
| androidx.media3:media3-datasource | 1.3.1 | Apache-2.0 |
| androidx.media3:media3-decoder | 1.3.1 | Apache-2.0 |
| androidx.media3:media3-exoplayer | 1.3.1 | Apache-2.0 |
| androidx.media3:media3-extractor | 1.3.1 | Apache-2.0 |
| androidx.media:media | 1.7.1 | Apache-2.0 |
| androidx.profileinstaller:profileinstaller | 1.4.0 | Apache-2.0 |
| androidx.recyclerview:recyclerview | 1.2.1 | Apache-2.0 |
| androidx.resourceinspection:resourceinspection-annotation | 1.0.1 | Apache-2.0 |
| androidx.savedstate:savedstate | 1.4.0 | Apache-2.0 |
| androidx.savedstate:savedstate-android | 1.4.0 | Apache-2.0 |
| androidx.savedstate:savedstate-ktx | 1.4.0 | Apache-2.0 |
| androidx.security:security-crypto | 1.1.0-alpha06 | Apache-2.0 |
| androidx.startup:startup-runtime | 1.2.0 | Apache-2.0 |
| androidx.tracing:tracing | 1.0.0 | Apache-2.0 |
| androidx.transition:transition | 1.5.0 | Apache-2.0 |
| androidx.vectordrawable:vectordrawable | 1.1.0 | Apache-2.0 |
| androidx.vectordrawable:vectordrawable-animated | 1.1.0 | Apache-2.0 |
| androidx.versionedparcelable:versionedparcelable | 1.1.1 | Apache-2.0 |
| androidx.viewpager2:viewpager2 | 1.0.0 | Apache-2.0 |
| androidx.viewpager:viewpager | 1.0.0 | Apache-2.0 |
| androidx.webkit:webkit | 1.14.0 | Apache-2.0 |
| com.fasterxml.jackson.core:jackson-annotations | 2.15.3 | Apache-2.0 |
| com.fasterxml.jackson.core:jackson-core | 2.15.3 | Apache-2.0 |
| com.fasterxml.jackson.core:jackson-databind | 2.15.3 | Apache-2.0 |
| com.fasterxml.jackson:jackson-bom | 2.15.3 | Apache-2.0 |
| com.google.android.material:material | 1.13.0 | Apache-2.0 |
| com.google.code.gson:gson | 2.8.9 | Apache-2.0 |
| com.google.crypto.tink:tink-android | 1.8.0 | Apache-2.0 |
| com.google.errorprone:error_prone_annotations | 2.15.0 | Apache-2.0 |
| com.google.guava:failureaccess | 1.0.1 | Apache-2.0 |
| com.google.guava:guava | 32.1.3-android | Apache-2.0 |
| com.google.guava:listenablefuture | 9999.0-empty-to-avoid-conflict-with-guava | Apache-2.0 |
| io.github.jonanorman.android.webviewup:core | 0.1.0 | MIT |
| org.jetbrains.kotlin:kotlin-bom | 1.8.22 | Apache-2.0 |
| org.jetbrains.kotlin:kotlin-stdlib | 2.0.21 | Apache-2.0 |
| org.jetbrains.kotlinx:kotlinx-coroutines-android | 1.9.0 | Apache-2.0 |
| org.jetbrains.kotlinx:kotlinx-coroutines-bom | 1.9.0 | Apache-2.0 |
| org.jetbrains.kotlinx:kotlinx-coroutines-core | 1.9.0 | Apache-2.0 |
| org.jetbrains.kotlinx:kotlinx-coroutines-core-jvm | 1.9.0 | Apache-2.0 |
| org.jetbrains.kotlinx:kotlinx-serialization-bom | 1.7.3 | Apache-2.0 |
| org.jetbrains.kotlinx:kotlinx-serialization-core | 1.7.3 | Apache-2.0 |
| org.jetbrains.kotlinx:kotlinx-serialization-core-jvm | 1.7.3 | Apache-2.0 |
| org.jetbrains:annotations | 23.0.0 | Apache-2.0 |
| org.jspecify:jspecify | 1.0.0 | Apache-2.0 |

## Licence texts

The AGPL-3.0 is in [LICENSE](LICENSE).

### MIT

```text
Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

### Apache License 2.0

```text
Apache License
                        Version 2.0, January 2004
                     http://www.apache.org/licenses/

TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION

1. Definitions.

   "License" shall mean the terms and conditions for use, reproduction,
   and distribution as defined by Sections 1 through 9 of this document.

   "Licensor" shall mean the copyright owner or entity authorized by
   the copyright owner that is granting the License.

   "Legal Entity" shall mean the union of the acting entity and all
   other entities that control, are controlled by, or are under common
   control with that entity. For the purposes of this definition,
   "control" means (i) the power, direct or indirect, to cause the
   direction or management of such entity, whether by contract or
   otherwise, or (ii) ownership of fifty percent (50%) or more of the
   outstanding shares, or (iii) beneficial ownership of such entity.

   "You" (or "Your") shall mean an individual or Legal Entity
   exercising permissions granted by this License.

   "Source" form shall mean the preferred form for making modifications,
   including but not limited to software source code, documentation
   source, and configuration files.

   "Object" form shall mean any form resulting from mechanical
   transformation or translation of a Source form, including but
   not limited to compiled object code, generated documentation,
   and conversions to other media types.

   "Work" shall mean the work of authorship, whether in Source or
   Object form, made available under the License, as indicated by a
   copyright notice that is included in or attached to the work
   (an example is provided in the Appendix below).

   "Derivative Works" shall mean any work, whether in Source or Object
   form, that is based on (or derived from) the Work and for which the
   editorial revisions, annotations, elaborations, or other modifications
   represent, as a whole, an original work of authorship. For the purposes
   of this License, Derivative Works shall not include works that remain
   separable from, or merely link (or bind by name) to the interfaces of,
   the Work and Derivative Works thereof.

   "Contribution" shall mean any work of authorship, including
   the original version of the Work and any modifications or additions
   to that Work or Derivative Works thereof, that is intentionally
   submitted to Licensor for inclusion in the Work by the copyright owner
   or by an individual or Legal Entity authorized to submit on behalf of
   the copyright owner. For the purposes of this definition, "submitted"
   means any form of electronic, verbal, or written communication sent
   to the Licensor or its representatives, including but not limited to
   communication on electronic mailing lists, source code control systems,
   and issue tracking systems that are managed by, or on behalf of, the
   Licensor for the purpose of discussing and improving the Work, but
   excluding communication that is conspicuously marked or otherwise
   designated in writing by the copyright owner as "Not a Contribution."

   "Contributor" shall mean Licensor and any individual or Legal Entity
   on behalf of whom a Contribution has been received by Licensor and
   subsequently incorporated within the Work.

2. Grant of Copyright License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   copyright license to reproduce, prepare Derivative Works of,
   publicly display, publicly perform, sublicense, and distribute the
   Work and such Derivative Works in Source or Object form.

3. Grant of Patent License. Subject to the terms and conditions of
   this License, each Contributor hereby grants to You a perpetual,
   worldwide, non-exclusive, no-charge, royalty-free, irrevocable
   (except as stated in this section) patent license to make, have made,
   use, offer to sell, sell, import, and otherwise transfer the Work,
   where such license applies only to those patent claims licensable
   by such Contributor that are necessarily infringed by their
   Contribution(s) alone or by combination of their Contribution(s)
   with the Work to which such Contribution(s) was submitted. If You
   institute patent litigation against any entity (including a
   cross-claim or counterclaim in a lawsuit) alleging that the Work
   or a Contribution incorporated within the Work constitutes direct
   or contributory patent infringement, then any patent licenses
   granted to You under this License for that Work shall terminate
   as of the date such litigation is filed.

4. Redistribution. You may reproduce and distribute copies of the
   Work or Derivative Works thereof in any medium, with or without
   modifications, and in Source or Object form, provided that You
   meet the following conditions:

   (a) You must give any other recipients of the Work or
       Derivative Works a copy of this License; and

   (b) You must cause any modified files to carry prominent notices
       stating that You changed the files; and

   (c) You must retain, in the Source form of any Derivative Works
       that You distribute, all copyright, patent, trademark, and
       attribution notices from the Source form of the Work,
       excluding those notices that do not pertain to any part of
       the Derivative Works; and

   (d) If the Work includes a "NOTICE" text file as part of its
       distribution, then any Derivative Works that You distribute must
       include a readable copy of the attribution notices contained
       within such NOTICE file, excluding those notices that do not
       pertain to any part of the Derivative Works, in at least one
       of the following places: within a NOTICE text file distributed
       as part of the Derivative Works; within the Source form or
       documentation, if provided along with the Derivative Works; or,
       within a display generated by the Derivative Works, if and
       wherever such third-party notices normally appear. The contents
       of the NOTICE file are for informational purposes only and
       do not modify the License. You may add Your own attribution
       notices within Derivative Works that You distribute, alongside
       or as an addendum to the NOTICE text from the Work, provided
       that such additional attribution notices cannot be construed
       as modifying the License.

   You may add Your own copyright statement to Your modifications and
   may provide additional or different license terms and conditions
   for use, reproduction, or distribution of Your modifications, or
   for any such Derivative Works as a whole, provided Your use,
   reproduction, and distribution of the Work otherwise complies with
   the conditions stated in this License.

5. Submission of Contributions. Unless You explicitly state otherwise,
   any Contribution intentionally submitted for inclusion in the Work
   by You to the Licensor shall be under the terms and conditions of
   this License, without any additional terms or conditions.
   Notwithstanding the above, nothing herein shall supersede or modify
   the terms of any separate license agreement you may have executed
   with Licensor regarding such Contributions.

6. Trademarks. This License does not grant permission to use the trade
   names, trademarks, service marks, or product names of the Licensor,
   except as required for reasonable and customary use in describing the
   origin of the Work and reproducing the content of the NOTICE file.

7. Disclaimer of Warranty. Unless required by applicable law or
   agreed to in writing, Licensor provides the Work (and each
   Contributor provides its Contributions) on an "AS IS" BASIS,
   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
   implied, including, without limitation, any warranties or conditions
   of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
   PARTICULAR PURPOSE. You are solely responsible for determining the
   appropriateness of using or redistributing the Work and assume any
   risks associated with Your exercise of permissions under this License.

8. Limitation of Liability. In no event and under no legal theory,
   whether in tort (including negligence), contract, or otherwise,
   unless required by applicable law (such as deliberate and grossly
   negligent acts) or agreed to in writing, shall any Contributor be
   liable to You for damages, including any direct, indirect, special,
   incidental, or consequential damages of any character arising as a
   result of this License or out of the use or inability to use the
   Work (including but not limited to damages for loss of goodwill,
   work stoppage, computer failure or malfunction, or any and all
   other commercial damages or losses), even if such Contributor
   has been advised of the possibility of such damages.

9. Accepting Warranty or Additional Liability. While redistributing
   the Work or Derivative Works thereof, You may choose to offer,
   and charge a fee for, acceptance of support, warranty, indemnity,
   or other liability obligations and/or rights consistent with this
   License. However, in accepting such obligations, You may act only
   on Your own behalf and on Your sole responsibility, not on behalf
   of any other Contributor, and only if You agree to indemnify,
   defend, and hold each Contributor harmless for any liability
   incurred by, or claims asserted against, such Contributor by reason
   of your accepting any such warranty or additional liability.

END OF TERMS AND CONDITIONS
```

### BSD-3-Clause (the names differ, see the tables)

```text
Copyright (c) 2016 Dropbox, Inc.
All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

### BSD-2-Clause (the names differ, see the tables)

```text
Copyright (c) Felix Böhm
All rights reserved.

Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are met:

Redistributions of source code must retain the above copyright notice, this list of conditions and the following disclaimer.

Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the following disclaimer in the documentation and/or other materials provided with the distribution.

THIS IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS,
EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
```

### ISC (the names differ, see the tables)

```text
ISC License

Copyright (c) 2021, Andrea Giammarchi, @WebReflection

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY
AND FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM
LOSS OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE
OR OTHER TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR
PERFORMANCE OF THIS SOFTWARE.
```

### Mozilla Public License 2.0

```text
Mozilla Public License Version 2.0
==================================

1. Definitions
--------------

1.1. "Contributor"
    means each individual or legal entity that creates, contributes to
    the creation of, or owns Covered Software.

1.2. "Contributor Version"
    means the combination of the Contributions of others (if any) used
    by a Contributor and that particular Contributor's Contribution.

1.3. "Contribution"
    means Covered Software of a particular Contributor.

1.4. "Covered Software"
    means Source Code Form to which the initial Contributor has attached
    the notice in Exhibit A, the Executable Form of such Source Code
    Form, and Modifications of such Source Code Form, in each case
    including portions thereof.

1.5. "Incompatible With Secondary Licenses"
    means

    (a) that the initial Contributor has attached the notice described
        in Exhibit B to the Covered Software; or

    (b) that the Covered Software was made available under the terms of
        version 1.1 or earlier of the License, but not also under the
        terms of a Secondary License.

1.6. "Executable Form"
    means any form of the work other than Source Code Form.

1.7. "Larger Work"
    means a work that combines Covered Software with other material, in 
    a separate file or files, that is not Covered Software.

1.8. "License"
    means this document.

1.9. "Licensable"
    means having the right to grant, to the maximum extent possible,
    whether at the time of the initial grant or subsequently, any and
    all of the rights conveyed by this License.

1.10. "Modifications"
    means any of the following:

    (a) any file in Source Code Form that results from an addition to,
        deletion from, or modification of the contents of Covered
        Software; or

    (b) any new file in Source Code Form that contains any Covered
        Software.

1.11. "Patent Claims" of a Contributor
    means any patent claim(s), including without limitation, method,
    process, and apparatus claims, in any patent Licensable by such
    Contributor that would be infringed, but for the grant of the
    License, by the making, using, selling, offering for sale, having
    made, import, or transfer of either its Contributions or its
    Contributor Version.

1.12. "Secondary License"
    means either the GNU General Public License, Version 2.0, the GNU
    Lesser General Public License, Version 2.1, the GNU Affero General
    Public License, Version 3.0, or any later versions of those
    licenses.

1.13. "Source Code Form"
    means the form of the work preferred for making modifications.

1.14. "You" (or "Your")
    means an individual or a legal entity exercising rights under this
    License. For legal entities, "You" includes any entity that
    controls, is controlled by, or is under common control with You. For
    purposes of this definition, "control" means (a) the power, direct
    or indirect, to cause the direction or management of such entity,
    whether by contract or otherwise, or (b) ownership of more than
    fifty percent (50%) of the outstanding shares or beneficial
    ownership of such entity.

2. License Grants and Conditions
--------------------------------

2.1. Grants

Each Contributor hereby grants You a world-wide, royalty-free,
non-exclusive license:

(a) under intellectual property rights (other than patent or trademark)
    Licensable by such Contributor to use, reproduce, make available,
    modify, display, perform, distribute, and otherwise exploit its
    Contributions, either on an unmodified basis, with Modifications, or
    as part of a Larger Work; and

(b) under Patent Claims of such Contributor to make, use, sell, offer
    for sale, have made, import, and otherwise transfer either its
    Contributions or its Contributor Version.

2.2. Effective Date

The licenses granted in Section 2.1 with respect to any Contribution
become effective for each Contribution on the date the Contributor first
distributes such Contribution.

2.3. Limitations on Grant Scope

The licenses granted in this Section 2 are the only rights granted under
this License. No additional rights or licenses will be implied from the
distribution or licensing of Covered Software under this License.
Notwithstanding Section 2.1(b) above, no patent license is granted by a
Contributor:

(a) for any code that a Contributor has removed from Covered Software;
    or

(b) for infringements caused by: (i) Your and any other third party's
    modifications of Covered Software, or (ii) the combination of its
    Contributions with other software (except as part of its Contributor
    Version); or

(c) under Patent Claims infringed by Covered Software in the absence of
    its Contributions.

This License does not grant any rights in the trademarks, service marks,
or logos of any Contributor (except as may be necessary to comply with
the notice requirements in Section 3.4).

2.4. Subsequent Licenses

No Contributor makes additional grants as a result of Your choice to
distribute the Covered Software under a subsequent version of this
License (see Section 10.2) or under the terms of a Secondary License (if
permitted under the terms of Section 3.3).

2.5. Representation

Each Contributor represents that the Contributor believes its
Contributions are its original creation(s) or it has sufficient rights
to grant the rights to its Contributions conveyed by this License.

2.6. Fair Use

This License is not intended to limit any rights You have under
applicable copyright doctrines of fair use, fair dealing, or other
equivalents.

2.7. Conditions

Sections 3.1, 3.2, 3.3, and 3.4 are conditions of the licenses granted
in Section 2.1.

3. Responsibilities
-------------------

3.1. Distribution of Source Form

All distribution of Covered Software in Source Code Form, including any
Modifications that You create or to which You contribute, must be under
the terms of this License. You must inform recipients that the Source
Code Form of the Covered Software is governed by the terms of this
License, and how they can obtain a copy of this License. You may not
attempt to alter or restrict the recipients' rights in the Source Code
Form.

3.2. Distribution of Executable Form

If You distribute Covered Software in Executable Form then:

(a) such Covered Software must also be made available in Source Code
    Form, as described in Section 3.1, and You must inform recipients of
    the Executable Form how they can obtain a copy of such Source Code
    Form by reasonable means in a timely manner, at a charge no more
    than the cost of distribution to the recipient; and

(b) You may distribute such Executable Form under the terms of this
    License, or sublicense it under different terms, provided that the
    license for the Executable Form does not attempt to limit or alter
    the recipients' rights in the Source Code Form under this License.

3.3. Distribution of a Larger Work

You may create and distribute a Larger Work under terms of Your choice,
provided that You also comply with the requirements of this License for
the Covered Software. If the Larger Work is a combination of Covered
Software with a work governed by one or more Secondary Licenses, and the
Covered Software is not Incompatible With Secondary Licenses, this
License permits You to additionally distribute such Covered Software
under the terms of such Secondary License(s), so that the recipient of
the Larger Work may, at their option, further distribute the Covered
Software under the terms of either this License or such Secondary
License(s).

3.4. Notices

You may not remove or alter the substance of any license notices
(including copyright notices, patent notices, disclaimers of warranty,
or limitations of liability) contained within the Source Code Form of
the Covered Software, except that You may alter any license notices to
the extent required to remedy known factual inaccuracies.

3.5. Application of Additional Terms

You may choose to offer, and to charge a fee for, warranty, support,
indemnity or liability obligations to one or more recipients of Covered
Software. However, You may do so only on Your own behalf, and not on
behalf of any Contributor. You must make it absolutely clear that any
such warranty, support, indemnity, or liability obligation is offered by
You alone, and You hereby agree to indemnify every Contributor for any
liability incurred by such Contributor as a result of warranty, support,
indemnity or liability terms You offer. You may include additional
disclaimers of warranty and limitations of liability specific to any
jurisdiction.

4. Inability to Comply Due to Statute or Regulation
---------------------------------------------------

If it is impossible for You to comply with any of the terms of this
License with respect to some or all of the Covered Software due to
statute, judicial order, or regulation then You must: (a) comply with
the terms of this License to the maximum extent possible; and (b)
describe the limitations and the code they affect. Such description must
be placed in a text file included with all distributions of the Covered
Software under this License. Except to the extent prohibited by statute
or regulation, such description must be sufficiently detailed for a
recipient of ordinary skill to be able to understand it.

5. Termination
--------------

5.1. The rights granted under this License will terminate automatically
if You fail to comply with any of its terms. However, if You become
compliant, then the rights granted under this License from a particular
Contributor are reinstated (a) provisionally, unless and until such
Contributor explicitly and finally terminates Your grants, and (b) on an
ongoing basis, if such Contributor fails to notify You of the
non-compliance by some reasonable means prior to 60 days after You have
come back into compliance. Moreover, Your grants from a particular
Contributor are reinstated on an ongoing basis if such Contributor
notifies You of the non-compliance by some reasonable means, this is the
first time You have received notice of non-compliance with this License
from such Contributor, and You become compliant prior to 30 days after
Your receipt of the notice.

5.2. If You initiate litigation against any entity by asserting a patent
infringement claim (excluding declaratory judgment actions,
counter-claims, and cross-claims) alleging that a Contributor Version
directly or indirectly infringes any patent, then the rights granted to
You by any and all Contributors for the Covered Software under Section
2.1 of this License shall terminate.

5.3. In the event of termination under Sections 5.1 or 5.2 above, all
end user license agreements (excluding distributors and resellers) which
have been validly granted by You or Your distributors under this License
prior to termination shall survive termination.

************************************************************************
*                                                                      *
*  6. Disclaimer of Warranty                                           *
*  -------------------------                                           *
*                                                                      *
*  Covered Software is provided under this License on an "as is"       *
*  basis, without warranty of any kind, either expressed, implied, or  *
*  statutory, including, without limitation, warranties that the       *
*  Covered Software is free of defects, merchantable, fit for a        *
*  particular purpose or non-infringing. The entire risk as to the     *
*  quality and performance of the Covered Software is with You.        *
*  Should any Covered Software prove defective in any respect, You     *
*  (not any Contributor) assume the cost of any necessary servicing,   *
*  repair, or correction. This disclaimer of warranty constitutes an   *
*  essential part of this License. No use of any Covered Software is   *
*  authorized under this License except under this disclaimer.         *
*                                                                      *
************************************************************************

************************************************************************
*                                                                      *
*  7. Limitation of Liability                                          *
*  --------------------------                                          *
*                                                                      *
*  Under no circumstances and under no legal theory, whether tort      *
*  (including negligence), contract, or otherwise, shall any           *
*  Contributor, or anyone who distributes Covered Software as          *
*  permitted above, be liable to You for any direct, indirect,         *
*  special, incidental, or consequential damages of any character      *
*  including, without limitation, damages for lost profits, loss of    *
*  goodwill, work stoppage, computer failure or malfunction, or any    *
*  and all other commercial damages or losses, even if such party      *
*  shall have been informed of the possibility of such damages. This   *
*  limitation of liability shall not apply to liability for death or   *
*  personal injury resulting from such party's negligence to the       *
*  extent applicable law prohibits such limitation. Some               *
*  jurisdictions do not allow the exclusion or limitation of           *
*  incidental or consequential damages, so this exclusion and          *
*  limitation may not apply to You.                                    *
*                                                                      *
************************************************************************

8. Litigation
-------------

Any litigation relating to this License may be brought only in the
courts of a jurisdiction where the defendant maintains its principal
place of business and such litigation shall be governed by laws of that
jurisdiction, without reference to its conflict-of-law provisions.
Nothing in this Section shall prevent a party's ability to bring
cross-claims or counter-claims.

9. Miscellaneous
----------------

This License represents the complete agreement concerning the subject
matter hereof. If any provision of this License is held to be
unenforceable, such provision shall be reformed only to the extent
necessary to make it enforceable. Any law or regulation which provides
that the language of a contract shall be construed against the drafter
shall not be used to construe this License against a Contributor.

10. Versions of the License
---------------------------

10.1. New Versions

Mozilla Foundation is the license steward. Except as provided in Section
10.3, no one other than the license steward has the right to modify or
publish new versions of this License. Each version will be given a
distinguishing version number.

10.2. Effect of New Versions

You may distribute the Covered Software under the terms of the version
of the License under which You originally received the Covered Software,
or under the terms of any subsequent version published by the license
steward.

10.3. Modified Versions

If you create software not governed by this License, and you want to
create a new license for such software, you may create and use a
modified version of this License if you rename the license and remove
any references to the name of the license steward (except to note that
such modified license differs from this License).

10.4. Distributing Source Code Form that is Incompatible With Secondary
Licenses

If You choose to distribute Source Code Form that is Incompatible With
Secondary Licenses under the terms of this version of the License, the
notice described in Exhibit B of this License must be attached.

Exhibit A - Source Code Form License Notice
-------------------------------------------

  This Source Code Form is subject to the terms of the Mozilla Public
  License, v. 2.0. If a copy of the MPL was not distributed with this
  file, You can obtain one at http://mozilla.org/MPL/2.0/.

If it is not possible or desirable to put the notice in a particular
file, then You may include the notice in a location (such as a LICENSE
file in a relevant directory) where a recipient would be likely to look
for such a notice.

You may add additional accurate notices of copyright ownership.

Exhibit B - "Incompatible With Secondary Licenses" Notice
---------------------------------------------------------

  This Source Code Form is "Incompatible With Secondary Licenses", as
  defined by the Mozilla Public License, v. 2.0.
```

### Unicode License 3.0

```text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 2020-2024 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.

SPDX-License-Identifier: Unicode-3.0

—

Portions of ICU4X may have been adapted from ICU4C and/or ICU4J.
ICU 1.8.1 to ICU 57.1 © 1995-2016 International Business Machines Corporation and others.
```

### Zlib

```text
Copyright notice for the Rust port:

 (C) 2016 Remi Rampin and adler32-rs contributors

  This software is provided 'as-is', without any express or implied
  warranty.  In no event will the authors be held liable for any damages
  arising from the use of this software.

  Permission is granted to anyone to use this software for any purpose,
  including commercial applications, and to alter it and redistribute it
  freely, subject to the following restrictions:

  1. The origin of this software must not be misrepresented; you must not
     claim that you wrote the original software. If you use this software
     in a product, an acknowledgment in the product documentation would be
     appreciated but is not required.
  2. Altered source versions must be plainly marked as such, and must not be
     misrepresented as being the original software.
  3. This notice may not be removed or altered from any source distribution.


Copyright notice for the original C code from the zlib project:

 (C) 1995-2017 Jean-loup Gailly and Mark Adler

  This software is provided 'as-is', without any express or implied
  warranty.  In no event will the authors be held liable for any damages
  arising from the use of this software.

  Permission is granted to anyone to use this software for any purpose,
  including commercial applications, and to alter it and redistribute it
  freely, subject to the following restrictions:

  1. The origin of this software must not be misrepresented; you must not
     claim that you wrote the original software. If you use this software
     in a product, an acknowledgment in the product documentation would be
     appreciated but is not required.
  2. Altered source versions must be plainly marked as such, and must not be
     misrepresented as being the original software.
  3. This notice may not be removed or altered from any source distribution.

  Jean-loup Gailly        Mark Adler
  jloup@gzip.org          madler@alumni.caltech.edu
```

### Boost Software License 1.0

```text
Boost Software License - Version 1.0 - August 17th, 2003

Permission is hereby granted, free of charge, to any person or organization
obtaining a copy of the software and accompanying documentation covered by
this license (the "Software") to use, reproduce, display, distribute,
execute, and transmit the Software, and to prepare derivative works of the
Software, and to permit third-parties to whom the Software is furnished to
do so, all subject to the following:

The copyright notices in the Software and this entire statement, including
the above license grant, this restriction and the following disclaimer,
must be included in all copies of the Software, in whole or in part, and
all derivative works of the Software, unless such copies or derivative
works are solely in the form of machine-executable object code generated by
a source language processor.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE, TITLE AND NON-INFRINGEMENT. IN NO EVENT
SHALL THE COPYRIGHT HOLDERS OR ANYONE DISTRIBUTING THE SOFTWARE BE LIABLE
FOR ANY DAMAGES OR OTHER LIABILITY, WHETHER IN CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.
```

### CC0 1.0

```text
Creative Commons CC0 1.0 Universal

<<beginOptional;name=ccOptionalIntro>> CREATIVE COMMONS CORPORATION IS NOT A LAW FIRM AND DOES NOT PROVIDE LEGAL SERVICES. DISTRIBUTION OF THIS DOCUMENT DOES NOT CREATE AN ATTORNEY-CLIENT RELATIONSHIP. CREATIVE COMMONS PROVIDES THIS INFORMATION ON AN "AS-IS" BASIS. CREATIVE COMMONS MAKES NO WARRANTIES REGARDING THE USE OF THIS DOCUMENT OR THE INFORMATION OR WORKS PROVIDED HEREUNDER, AND DISCLAIMS LIABILITY FOR DAMAGES RESULTING FROM THE USE OF THIS DOCUMENT OR THE INFORMATION OR WORKS PROVIDED HEREUNDER.  <<endOptional>>

Statement of Purpose

The laws of most jurisdictions throughout the world automatically confer exclusive Copyright and Related Rights (defined below) upon the creator and subsequent owner(s) (each and all, an "owner") of an original work of authorship and/or a database (each, a "Work").

Certain owners wish to permanently relinquish those rights to a Work for the purpose of contributing to a commons of creative, cultural and scientific works ("Commons") that the public can reliably and without fear of later claims of infringement build upon, modify, incorporate in other works, reuse and redistribute as freely as possible in any form whatsoever and for any purposes, including without limitation commercial purposes. These owners may contribute to the Commons to promote the ideal of a free culture and the further production of creative, cultural and scientific works, or to gain reputation or greater distribution for their Work in part through the use and efforts of others.

For these and/or other purposes and motivations, and without any expectation of additional consideration or compensation, the person associating CC0 with a Work (the "Affirmer"), to the extent that he or she is an owner of Copyright and Related Rights in the Work, voluntarily elects to apply CC0 to the Work and publicly distribute the Work under its terms, with knowledge of his or her Copyright and Related Rights in the Work and the meaning and intended legal effect of CC0 on those rights.

1. Copyright and Related Rights. A Work made available under CC0 may be protected by copyright and related or neighboring rights ("Copyright and Related Rights"). Copyright and Related Rights include, but are not limited to, the following:

     i. the right to reproduce, adapt, distribute, perform, display, communicate, and translate a Work;

     ii. moral rights retained by the original author(s) and/or performer(s);

     iii. publicity and privacy rights pertaining to a person's image or likeness depicted in a Work;

     iv. rights protecting against unfair competition in regards to a Work, subject to the limitations in paragraph 4(a), below;

     v. rights protecting the extraction, dissemination, use and reuse of data in a Work;

     vi. database rights (such as those arising under Directive 96/9/EC of the European Parliament and of the Council of 11 March 1996 on the legal protection of databases, and under any national implementation thereof, including any amended or successor version of such directive); and

     vii. other similar, equivalent or corresponding rights throughout the world based on applicable law or treaty, and any national implementations thereof.

2. Waiver. To the greatest extent permitted by, but not in contravention of, applicable law, Affirmer hereby overtly, fully, permanently, irrevocably and unconditionally waives, abandons, and surrenders all of Affirmer's Copyright and Related Rights and associated claims and causes of action, whether now known or unknown (including existing as well as future claims and causes of action), in the Work (i) in all territories worldwide, (ii) for the maximum duration provided by applicable law or treaty (including future time extensions), (iii) in any current or future medium and for any number of copies, and (iv) for any purpose whatsoever, including without limitation commercial, advertising or promotional purposes (the "Waiver"). Affirmer makes the Waiver for the benefit of each member of the public at large and to the detriment of Affirmer's heirs and successors, fully intending that such Waiver shall not be subject to revocation, rescission, cancellation, termination, or any other legal or equitable action to disrupt the quiet enjoyment of the Work by the public as contemplated by Affirmer's express Statement of Purpose.

3. Public License Fallback. Should any part of the Waiver for any reason be judged legally invalid or ineffective under applicable law, then the Waiver shall be preserved to the maximum extent permitted taking into account Affirmer's express Statement of Purpose. In addition, to the extent the Waiver is so judged Affirmer hereby grants to each affected person a royalty-free, non transferable, non sublicensable, non exclusive, irrevocable and unconditional license to exercise Affirmer's Copyright and Related Rights in the Work (i) in all territories worldwide, (ii) for the maximum duration provided by applicable law or treaty (including future time extensions), (iii) in any current or future medium and for any number of copies, and (iv) for any purpose whatsoever, including without limitation commercial, advertising or promotional purposes (the "License"). The License shall be deemed effective as of the date CC0 was applied by Affirmer to the Work. Should any part of the License for any reason be judged legally invalid or ineffective under applicable law, such partial invalidity or ineffectiveness shall not invalidate the remainder of the License, and in such case Affirmer hereby affirms that he or she will not (i) exercise any of his or her remaining Copyright and Related Rights in the Work or (ii) assert any associated claims and causes of action with respect to the Work, in either case contrary to Affirmer's express Statement of Purpose.

4. Limitations and Disclaimers.

     a. No trademark or patent rights held by Affirmer are waived, abandoned, surrendered, licensed or otherwise affected by this document.

     b. Affirmer offers the Work as-is and makes no representations or warranties of any kind concerning the Work, express, implied, statutory or otherwise, including without limitation warranties of title, merchantability, fitness for a particular purpose, non infringement, or the absence of latent or other defects, accuracy, or the present or absence of errors, whether or not discoverable, all to the greatest extent permissible under applicable law.

     c. Affirmer disclaims responsibility for clearing rights of other persons that may apply to the Work or any use thereof, including without limitation any person's Copyright and Related Rights in the Work. Further, Affirmer disclaims responsibility for obtaining any necessary consents, permissions or other rights required for any use of the Work.

     d. Affirmer understands and acknowledges that Creative Commons is not a party to this document and has no duty or obligation with respect to this CC0 or use of the Work.
```

### CDLA-Permissive-2.0

```text
# Community Data License Agreement - Permissive - Version 2.0

This is the Community Data License Agreement - Permissive, Version
2.0 (the "agreement"). Data Provider(s) and Data Recipient(s) agree
as follows:

## 1. Provision of the Data

1.1. A Data Recipient may use, modify, and share the Data made
available by Data Provider(s) under this agreement if that Data
Recipient follows the terms of this agreement.

1.2. This agreement does not impose any restriction on a Data
Recipient's use, modification, or sharing of any portions of the
Data that are in the public domain or that may be used, modified,
or shared under any other legal exception or limitation.

## 2. Conditions for Sharing Data

2.1. A Data Recipient may share Data, with or without modifications, so
long as the Data Recipient makes available the text of this agreement
with the shared Data.

## 3. No Restrictions on Results

3.1. This agreement does not impose any restriction or obligations
with respect to the use, modification, or sharing of Results.

## 4. No Warranty; Limitation of Liability

4.1. All Data Recipients receive the Data subject to the following
terms:

THE DATA IS PROVIDED ON AN "AS IS" BASIS, WITHOUT REPRESENTATIONS,
WARRANTIES OR CONDITIONS OF ANY KIND, EITHER EXPRESS OR IMPLIED
INCLUDING, WITHOUT LIMITATION, ANY WARRANTIES OR CONDITIONS OF TITLE,
NON-INFRINGEMENT, MERCHANTABILITY OR FITNESS FOR A PARTICULAR PURPOSE.

NO DATA PROVIDER SHALL HAVE ANY LIABILITY FOR ANY DIRECT, INDIRECT,
INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING
WITHOUT LIMITATION LOST PROFITS), HOWEVER CAUSED AND ON ANY THEORY OF
LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING
NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE DATA OR RESULTS,
EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGES.

## 5. Definitions

5.1. "Data" means the material received by a Data Recipient under
this agreement.

5.2. "Data Provider" means any person who is the source of Data
provided under this agreement and in reliance on a Data Recipient's
agreement to its terms.

5.3. "Data Recipient" means any person who receives Data directly
or indirectly from a Data Provider and agrees to the terms of this
agreement.

5.4. "Results" means any outcome obtained by computational analysis
of Data, including for example machine learning models and models'
insights.
```

### The Unlicense

```text
This is free and unencumbered software released into the public domain.

Anyone is free to copy, modify, publish, use, compile, sell, or
distribute this software, either in source code form or as a compiled
binary, for any purpose, commercial or non-commercial, and by any
means.

In jurisdictions that recognize copyright laws, the author or authors
of this software dedicate any and all copyright interest in the
software to the public domain. We make this dedication for the benefit
of the public at large and to the detriment of our heirs and
successors. We intend this dedication to be an overt act of
relinquishment in perpetuity of all present and future rights to this
software under copyright law.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR ANY CLAIM, DAMAGES OR
OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE,
ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.

For more information, please refer to <http://unlicense.org/>
```

### Blue Oak Model License 1.0.0

```text
# Blue Oak Model License

Version 1.0.0

## Purpose

This license gives everyone as much permission to work with
this software as possible, while protecting contributors
from liability.

## Acceptance

In order to receive this license, you must agree to its
rules.  The rules of this license are both obligations
under that agreement and conditions to your license.
You must not do anything with this software that triggers
a rule that you cannot or will not follow.

## Copyright

Each contributor licenses you to do everything with this
software that would otherwise infringe that contributor's
copyright in it.

## Notices

You must ensure that everyone who gets a copy of
any part of this software from you, with or without
changes, also gets the text of this license or a link to
<https://blueoakcouncil.org/license/1.0.0>.

## Excuse

If anyone notifies you in writing that you have not
complied with [Notices](#notices), you can keep your
license by taking all practical steps to comply within 30
days after the notice.  If you do not do so, your license
ends immediately.

## Patent

Each contributor licenses you to do everything with this
software that would otherwise infringe any patent claims
they can license or become able to license.

## Reliability

No contributor can revoke this license.

## No Liability

***As far as the law allows, this software comes as is,
without any warranty or condition, and no contributor
will be liable to anyone for any damages related to this
software or this license, under any kind of legal claim.***
```

### SIL Open Font License 1.1 (the names differ, see the fonts)

```text
Copyright 2011 The Bitter Project Authors (https://github.com/solmatas/BitterPro) Bitter-Italic[wght].ttf: Copyright 2011 The Bitter Project Authors (https://github.com/solmatas/BitterPro)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
http://scripts.sil.org/OFL


-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide
development of collaborative font projects, to support the font creation
efforts of academic and linguistic communities, and to provide a free and
open framework in which fonts may be shared and improved in partnership
with others.

The OFL allows the licensed fonts to be used, studied, modified and
redistributed freely as long as they are not sold by themselves. The
fonts, including any derivative works, can be bundled, embedded,
redistributed and/or sold with any software provided that any reserved
names are not used by derivative works. The fonts and derivatives,
however, cannot be released under any other type of license. The
requirement for fonts to remain under this license does not apply
to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright
Holder(s) under this license and clearly marked as such. This may
include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the
copyright statement(s).

"Original Version" refers to the collection of Font Software components as
distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting,
or substituting -- in part or in whole -- any of the components of the
Original Version, by changing formats or by porting the Font Software to a
new environment.

"Author" refers to any designer, engineer, programmer, technical
writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining
a copy of the Font Software, to use, study, copy, merge, embed, modify,
redistribute, and sell modified and unmodified copies of the Font
Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components,
in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled,
redistributed and/or sold with any software, provided that each copy
contains the above copyright notice and this license. These can be
included either as stand-alone text files, human-readable headers or
in the appropriate machine-readable metadata fields within text or
binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font
Name(s) unless explicit written permission is granted by the corresponding
Copyright Holder. This restriction only applies to the primary font name as
presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font
Software shall not be used to promote, endorse or advertise any
Modified Version, except to acknowledge the contribution(s) of the
Copyright Holder(s) and the Author(s) or with their explicit written
permission.

5) The Font Software, modified or unmodified, in part or in whole,
must be distributed entirely under this license, and must not be
distributed under any other license. The requirement for fonts to
remain under this license does not apply to any document created
using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are
not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT
OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE
COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL
DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM
OTHER DEALINGS IN THE FONT SOFTWARE.
```

