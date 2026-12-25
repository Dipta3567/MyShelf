# Security

## Reporting a problem

Please do not write about a security problem in a public issue.

If this repository shows the button **Security > Report a vulnerability**, use it. Otherwise open an issue that says only "I found a security problem, how can I send it to you?", without details.

Useful to know: the version (Windows or Android), what you did, and what happened. If a file causes it, please make a small example. Never send a book that you may not share.

MyShelf is a hobby project of one person. There is no promised time for an answer and no reward.

This file is about MyShelf only. [Readest](https://github.com/readest/readest) is a separate project with its own contacts.

## Supported versions

Only the newest release.

## What MyShelf protects

| What | How |
|---|---|
| Your book files | Books are only read. Moving, renaming and deleting need a button press and a confirmation |
| Your PC or phone, from books made by strangers | Scripts in books never run. Pages are cleaned before they are shown. On Windows a separate process with limits for memory and time reads each file for the library |
| What you read | No account, no tracking. Every online feature is off until you switch it on. Pictures from the internet inside a book are blocked |
| Wi-Fi sync | Only while its window is open, with a new code each time, encrypted, only inside your own network |
| Backups | Checked before anything is restored. New servers and accounts are shown to you first |

## What it cannot promise

- A damaged or very large book or dictionary can still make a window slow or empty. Close it, or remove the dictionary.
- Restore only backups that you made yourself.
- The programs are not signed, because a certificate costs money. Compare the checksum with `SHA256.txt` of the release.
- On Windows, pages are shown by Microsoft's WebView2, on Android by the system's WebView. Keep both up to date.
- The code was checked by AI, not by a security professional. Unknown problems are possible.
