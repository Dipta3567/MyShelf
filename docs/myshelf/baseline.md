# Measurements

This PC: Windows 11, i5-13450HX, 16 GB. 10,000 generated books (EPUB and PDF, copies, damaged files). Script: `scripts/dev/check_many.mjs`, real program (build 22), 25 December 2026. Build 23 on the same evening, while other things ran: 82 s to read all, start 1.6 s, 300 MB, groups 0.13 to 0.21 s, search 0.25 s, worst picture 57 ms.

| What | Target | Measured |
|---|---|---|
| First books on the screen after adding the folder | - | 0.8 s |
| All 10,000 files read and grouped | - | 149 s |
| Memory while reading them (program, workers and web view together) | - | at most 859 MB |
| Library ready after start | under 3 s | 1.3 s |
| Memory in the library screen | under 600 MB | 303 MB |
| Switch the grouping | under 0.5 s | 0.11 to 0.14 s |
| Search by title or author | under 0.3 s | 0.23 s from the last letter |
| Scrolling | no freeze over 1 s | 95% of the pictures within 25 ms, worst 42 ms |
| Index of the text of 9,019 books | - | 70 s, 247 MB (earlier build) |
| Search in the text of all books | - | 12 to 540 ms (earlier build) |

## Imitated weak PC, 10,000 books

The old laptop was not tested. For this the program got at most 1.5 GB of memory and only two of the slow cores of this PC. Light mode switched itself on. The disk is still a fast one. Build 22.

| What | Target (three times the normal one) | Measured |
|---|---|---|
| All 10,000 files read and grouped | - | 879 s, at most 486 MB |
| Library ready after start | under 9 s | 2.8 s |
| Memory in the library screen | under 600 MB | 280 MB |
| Switch the grouping | under 1.5 s | 0.25 to 0.51 s |
| Search by title or author | under 0.9 s | 0.52 s |
| Scrolling | no freeze over 1 s | 95% of the pictures within 33 ms, worst 82 ms |

## Android, 10,000 books

Emulator with Android 16, 2 GB of memory, 4 cores, and the graphics chip of this PC. Script: `scripts/dev/check_android_many.mjs`, build 22, 25 December 2026. Build 23: 328 s to read all with at most 311 MB, start 2.9 s, 285 MB, groups 0.11 to 0.16 s, search 0.47 s, worst picture 87 ms. A phone has a slower processor and slower storage, so expect higher times there.

| What | Target | Measured |
|---|---|---|
| First books on the screen after adding the folder | - | 2.7 s |
| All 10,000 files read and grouped | - | 5.3 minutes, at most 285 MB |
| Library ready after start | under 5 s | 3.1 s (build 16: 6.9 s right after switching the phone on) |
| Looking for changes | under 20 s | 3 s |
| Memory in the library screen, with the web view | under 350 MB | 287 MB |
| Switch the grouping | under 1 s | 0.11 to 0.15 s |
| Search by title or author | under 0.5 s | 0.42 s |
| Scrolling | no freeze over 1 s | 95% of the pictures within 35 ms, worst 86 ms |

An emulator without a graphics chip misses these targets (start 15 s, search 4 s). Start it with `-gpu host`.
