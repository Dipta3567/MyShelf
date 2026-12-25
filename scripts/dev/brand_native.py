"""Step 2: gives the Windows and Android parts MyShelf's own name and address, and takes out
the updater, crash reports, Discord, shop, sign-in and other outside services.

Runs once. Every replacement must be found, or the script stops, so that a change in a newer
Readest version is noticed.

    python -I scripts/dev/brand_native.py apps/readest-app

It also renames the helper for the Windows Explorer, which MyShelf neither builds nor installs since build 23.
"""
import json
import re
import shutil
import sys
from pathlib import Path

app = Path(sys.argv[1])
native = app / "src-tauri"


def edit(path, *changes, everywhere=False):
    path = native / path if not str(path).startswith("..") else app / str(path)[3:]
    text = path.read_text(encoding="utf-8")
    for old, new in changes:
        if old not in text:
            sys.exit(f"{path}: not found: {old[:80]!r}")
        text = text.replace(old, new)
    path.write_text(text, encoding="utf-8", newline="\n")


def cut(path, *pairs):
    """Removes from the first text up to (not including) the second."""
    file = native / path
    text = file.read_text(encoding="utf-8")
    for start, end in pairs:
        a = text.find(start)
        b = text.find(end, a + len(start))
        if a < 0 or b < 0:
            sys.exit(f"{path}: cannot cut from {start[:60]!r} to {end[:60]!r}")
        text = text[:a] + text[b:]
    file.write_text(text, encoding="utf-8", newline="\n")


# ---- tauri.conf.json
path = native / "tauri.conf.json"
conf = json.loads(path.read_text(encoding="utf-8"))
conf.update(productName="MyShelf", mainBinaryName="myshelf", identifier="com.myshelf.reader")
conf["build"]["beforeBuildCommand"] = "pnpm build"
own = "'self' blob: data: asset: http://asset.localhost"
conf["app"]["security"]["csp"] = {
    "default-src": f"{own} http://rangefile.localhost ipc: http://ipc.localhost",
    # The page itself may only reach these. Everything else goes through Rust, after the
    # switch of that feature was checked (src/myshelf/network.ts).
    "connect-src": f"{own} http://rangefile.localhost ipc: http://ipc.localhost http://127.0.0.1:* https://*.wikipedia.org https://*.wiktionary.org wss://api.msedgeservices.com",
    "img-src": f"{own} http://127.0.0.1:*",
    "media-src": f"{own} http://127.0.0.1:*",
    "style-src": "'self' 'unsafe-inline' blob: asset: http://asset.localhost https://cdn.jsdelivr.net https://fonts.googleapis.com https://cdnjs.cloudflare.com",
    "font-src": f"{own} tauri: https://cdn.jsdelivr.net https://fonts.gstatic.com https://cdnjs.cloudflare.com",
    "frame-src": "'self' blob: asset: http://asset.localhost",
    "script-src": "'self' 'wasm-unsafe-eval' blob:",
    "object-src": "'none'",
    "base-uri": "'self'",
    "form-action": "'none'",
}
scope = conf["app"]["security"]["assetProtocol"]["scope"]["allow"]
scope[scope.index("**/Readest/**/*")] = "**/MyShelf/**/*"
conf["bundle"]["windows"]["nsis"]["installMode"] = "currentUser"
conf["bundle"]["createUpdaterArtifacts"] = False
conf["bundle"]["publisher"] = "MyShelf"
for item in conf["bundle"]["fileAssociations"]:
    if item["ext"] == ["rbooks"]:
        item.update(name="MyShelf Book Package", description="MyShelf Book Package",
                    contentTypes=["com.myshelf.books"], mimeType="application/x-myshelf-books")
    item["contentTypes"] = [t.replace("com.readest.", "com.myshelf.") for t in item["contentTypes"]]
plugins = conf["plugins"]
plugins["cli"]["description"] = "MyShelf"
plugins["deep-link"] = {"mobile": [{"scheme": ["myshelf"], "appLink": False}], "desktop": {"schemes": ["myshelf"]}}
del plugins["updater"]
path.write_text(json.dumps(conf, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")

path = native / "tauri.windows.conf.json"
edit("tauri.windows.conf.json", ("readest_thumbnail.dll", "myshelf_thumbnail.dll"))

# ---- capabilities
gone = {"oauth:allow-start", "oauth:allow-cancel", "sign-in-with-apple:default", "sentry:default", "updater:default",
        "shell:default", "allow-start-server", "allow-set-webview-info", "allow-is-updater-disabled",
        "allow-start-apple-sign-in", "allow-auth-with-safari", "allow-update-book-presence",
        "allow-clear-book-presence", "allow-spawn-fresh-browser", "allow-verify-update-signature",
        "allow-install-nightly-update"}
for name in ("default", "desktop"):
    path = native / f"capabilities/{name}.json"
    cap = json.loads(path.read_text(encoding="utf-8"))
    cap["windows"] = [w for w in cap["windows"] if w != "updater"]
    keep = []
    for p in cap["permissions"]:
        ident = p if isinstance(p, str) else p["identifier"]
        if ident in gone or ident in ("opener:allow-open-url", "shell:allow-spawn"):
            continue
        if ident == "http:default":
            p["allow"] = [{"url": u} for u in ("http://*:*", "https://*:*", "http://*", "https://*")]
        if isinstance(p, dict):
            for a in p.get("allow", []):
                if "path" in a:
                    a["path"] = a["path"].replace("Readest", "MyShelf")
            p["allow"] = [a for a in p["allow"] if "Foliate" not in a.get("path", "")]
        keep.append(p)
    cap["permissions"] = keep
    path.write_text(json.dumps(cap, indent=2) + "\n", encoding="utf-8", newline="\n")

# ---- build.rs
cut("build.rs", ("    propagate_sentry_dsn();\n", "    propagate_app_version();"),
    ("/// Bake the Sentry DSN", "fn build_windows_thumbnail"))
text = (native / "build.rs").read_text(encoding="utf-8")
for c in gone:
    if c.startswith("allow-"):
        text = text.replace(f'            "{c[6:].replace("-", "_")}",\n', "")
(native / "build.rs").write_text(text, encoding="utf-8", newline="\n")

# ---- Cargo.toml
cut("Cargo.toml", ("# Crash/error reporting.", '[target."cfg(target_os = \\"macos\\")".dependencies]'))
edit("Cargo.toml", ('minisign-verify = "0.2"\n', ""), ('tauri-plugin-oauth = "2"\n', ""), ('tauri-plugin-shell = "2"\n', ""),
     ('tauri-plugin-sign-in-with-apple = "1.0.2"\n', ""), ('tauri-plugin-updater = "2"\n', ""),
     ('discord-rich-presence = "1.0.0"\n', ""),
     ('description = "Your online library"', 'description = "MyShelf, a private ebook library and reader"'),
     ('license = ""', 'license = "AGPL-3.0"'),
     ("[dependencies]\n", '[dependencies]\n# The library: database, scanning, grouping, progress (crates/myshelf-core).\nmyshelf-core = { path = "../../../crates/myshelf-core" }\n'))

# ---- lib.rs
cut("src/lib.rs",
    ("#[cfg(not(target_os = \"ios\"))]\nuse tauri_plugin_sign_in_with_apple", "\n#[cfg(desktop)]\nuse tauri::{Listener"),
    ('#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]\nmod discord_rpc;', '#[cfg(any(target_os = "android", test))]\nmod eink'),
    ("mod nightly_update;\n", "mod parser_common;"),
    ("mod sentry_config;\n#[cfg(desktop)]\nmod spawn", "mod transfer_file;"),
    ('#[cfg(target_os = "android")]\nuse tauri_plugin_native_bridge::{NativeBridgeExt', "use transfer_file::"),
    ("#[command]\nasync fn start_server", "#[tauri::command]\nfn get_environment"),
    ("// Pure decision for whether the in-app updater", "#[derive(serde::Serialize)]\nstruct WebViewInfo"),
    ("    // Initialize Sentry as early", "    let builder = tauri::Builder::<AppRuntime>::new();"),
    ("        .plugin(tauri_plugin_oauth::init())\n", "        .invoke_handler"),
    ("            start_server,\n", "            download_file,"),
    ("            set_webview_info,\n", "            get_webview_version,"),
    ("            #[cfg(desktop)]\n            is_updater_disabled,\n", "            allow_paths_in_scopes,"),
    ('            #[cfg(target_os = "macos")]\n            macos::safari_auth::auth', '            #[cfg(target_os = "macos")]\n            macos::traffic_light::set_traffic'),
    ('            #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]\n            discord_rpc::update', "            clip_url::clip_url,"),
    ("            #[cfg(desktop)]\n            spawn_fresh_browser", "        ])\n"),
    ("        .plugin(tauri_plugin_shell::init())\n", "        .plugin(tauri_plugin_opener"),
    ("    #[cfg(desktop)]\n    let builder = builder.plugin(tauri_plugin_updater", "    // Strip invalid geometry"),
    ('    #[cfg(target_os = "macos")]\n    let builder = builder.plugin(macos::safari_auth', '    #[cfg(any(target_os = "ios", target_os = "android"))]\n    let builder = builder.plugin(tauri_plugin_haptics'),
    ("    let builder = match sentry_guard", "    builder\n        .setup"),
    ('            #[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]\n            {\n                use std::sync::{Arc, Mutex};', "            app.manage(localsend"),
    ("            // The in-app updater is hidden", "            // One id per app run."),
    ("                    if ({updater_disabled})", "                    window.addEventListener('DOMContentLoaded'"),
    ("                .on_navigation(move |url| {", "            #[cfg(desktop)]\n            let win_builder = {\n                let work_area"))
edit("src/lib.rs",
     ("            let app_handle = app.handle().clone();\n            let win_builder", "            let win_builder"),
     ("                .initialization_script(&init_script)\n            #[cfg(desktop)]", "                .initialization_script(&init_script);\n\n            #[cfg(desktop)]"),
     ("                is_appimage = is_appimage,\n                updater_disabled = updater_disabled\n", "                is_appimage = is_appimage\n"),
     ('.title("Readest")', '.title("MyShelf")'),
     ('"com.bilingify.readest"', '"com.myshelf.reader"'),
     ("use tauri::{command, Emitter, WebviewUrl, WebviewWindowBuilder, Window};", "use tauri::{command, Emitter, WebviewUrl, WebviewWindowBuilder};"),
     ("mod media_proxy;\n", "mod media_proxy;\nmod myshelf;\n"),
     ("pub fn run() {\n", "pub fn run() {\n    // A second copy of this program, started by the library to read one book file at a time.\n    if myshelf_core::worker::run_if_asked() {\n        return;\n    }\n\n"))
for name in ("discord_rpc", "nightly_update", "sentry_config", "spawn_fresh_browser"):
    (native / f"src/{name}.rs").unlink()

for f in ("src/linux_single_instance.rs", "src/range_file.rs", "src/transfer_file.rs"):
    text = (native / f).read_text(encoding="utf-8")
    text = (text.replace("com.bilingify.readest", "com.myshelf.reader").replace("/com/bilingify/readest", "/com/myshelf/reader")
            .replace("/Readest/", "/MyShelf/"))
    (native / f).write_text(text, encoding="utf-8", newline="\n")
edit("src/android/eink.rs", ("Java_com_bilingify_readest_MainActivity", "Java_com_myshelf_reader_MainActivity"))
edit("src/windows/explorer_thumbnails.rs", (r"Software\Readest", r"Software\MyShelf"),
     ("{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}", "{6B0D4C1E-52B7-4B0A-9E5D-7A3C1F9E2D48}"))

# ---- Explorer pictures (separate DLL) and the installer
text = (native / "nsis/installer-hooks.nsh").read_text(encoding="utf-8")
text = (text.replace("{A1B2C3D4-E5F6-7890-ABCD-EF1234567890}", "{6B0D4C1E-52B7-4B0A-9E5D-7A3C1F9E2D48}")
        .replace("readest_thumbnail.dll", "myshelf_thumbnail.dll").replace("READEST", "MYSHELF").replace("Readest", "MyShelf"))
(native / "nsis/installer-hooks.nsh").write_text(text, encoding="utf-8", newline="\n")
for f in ("com_provider.rs", "extraction.rs", "preview.rs", "mod.rs"):
    file = app / "extensions/windows-thumbnail/src" / f
    if not file.exists():
        continue
    text = file.read_text(encoding="utf-8")
    text = text.replace("Readest", "MyShelf").replace("readest", "myshelf")
    file.write_text(text, encoding="utf-8", newline="\n")

# ---- Android
java = native / "gen/android/app/src"
for kind in ("main", "test"):
    new = java / kind / "java/com/myshelf/reader"
    new.mkdir(parents=True, exist_ok=True)
    for f in (java / kind / "java/com/bilingify/readest").glob("*.kt"):
        text = f.read_text(encoding="utf-8").replace("com.bilingify.readest", "com.myshelf.reader")
        (new / f.name).write_text(text, encoding="utf-8", newline="\n")
        f.unlink()
cut("gen/android/app/build.gradle.kts",
    ("        // Sentry DSN precedence", '        applicationId = "'),
    ('    implementation("io.sentry:sentry-android', '    testImplementation("junit'),
    ("        // Plain-http LAN media servers", "        manifestPlaceholders"))
edit("gen/android/app/build.gradle.kts", ("com.bilingify.readest", "com.myshelf.reader"),
     ('        manifestPlaceholders["usesCleartextTraffic"] = "true"\n        applicationId',
      '        // No unencrypted traffic, except to this device itself (res/xml/network_security.xml).\n        manifestPlaceholders["usesCleartextTraffic"] = "false"\n        applicationId'))
cut("gen/android/app/src/main/AndroidManifest.xml",
    ('    <uses-permission android:name="android.permission.REQUEST_INSTALL', "    <!-- LocalSend"),
    ('    <uses-permission android:name="com.android.vending.BILLING" />\n', '    <uses-permission android:name="android.permission.READ_EXT'),
    ("        <!-- Sentry auto-init", "        <activity"),
    ('            <intent-filter android:label="oauth">', "            <intent-filter>\n                <action android:name=\"android.intent.action.MAIN\""),
    ('            <intent-filter android:autoVerify="true" >', "            <intent-filter >"))
text = (native / "gen/android/app/src/main/AndroidManifest.xml").read_text(encoding="utf-8")
a = text.index("            <!-- DEEP LINK PLUGIN. AUTO-GENERATED. DO NOT REMOVE. -->")
b = text.rindex("            <!-- DEEP LINK PLUGIN. AUTO-GENERATED. DO NOT REMOVE. -->")
block = text[a:b]
end = block.index("</intent-filter>") + len("</intent-filter>\n")
text = text[:a] + block[:end].replace('android:scheme="readest"', 'android:scheme="myshelf"') + text[b:]
text = text.replace("application/x-readest-books", "application/x-myshelf-books")
text = text.replace('        android:usesCleartextTraffic="${usesCleartextTraffic}">',
                    '        android:allowBackup="false"\n        android:networkSecurityConfig="@xml/network_security"\n        android:usesCleartextTraffic="${usesCleartextTraffic}">', 1)
(native / "gen/android/app/src/main/AndroidManifest.xml").write_text(text, encoding="utf-8", newline="\n")
(native / "gen/android/app/src/main/res/xml/network_security.xml").write_text(
    '<?xml version="1.0" encoding="utf-8"?>\n<!-- Only encrypted connections. The exception is this device itself: sound and pictures from a\n     book reach the page through 127.0.0.1. -->\n<network-security-config>\n    <base-config cleartextTrafficPermitted="false" />\n    <domain-config cleartextTrafficPermitted="true">\n        <domain includeSubdomains="false">127.0.0.1</domain>\n        <domain includeSubdomains="false">localhost</domain>\n        <domain includeSubdomains="true">tauri.localhost</domain>\n        <domain includeSubdomains="true">asset.localhost</domain>\n        <domain includeSubdomains="true">ipc.localhost</domain>\n        <domain includeSubdomains="true">rangefile.localhost</domain>\n    </domain-config>\n</network-security-config>\n',
    encoding="utf-8", newline="\n")
perm = native / "plugins/tauri-plugin-native-bridge/permissions/default.toml"
text = perm.read_text(encoding="utf-8")
text = re.sub(r'  "allow-(auth-with[a-z-]+|install-package|iap[a-z-]+|get-storefront-region-code)",\n', "", text)
perm.write_text(text, encoding="utf-8", newline="\n")
for file in (native / "plugins").glob("*/android/src/main/java/**/*.kt"):
    text = file.read_text(encoding="utf-8")
    new = text.replace('"readest://', '"myshelf://').replace("a readest://", "a myshelf://").replace('"Readest Vocabulary"', '"MyShelf Vocabulary"')
    if new != text:
        file.write_text(new, encoding="utf-8", newline="\n")
        print("links:", file.name)
edit("../src/services/constants.ts", ("export const DATA_SUBDIR = 'Readest';", "export const DATA_SUBDIR = 'MyShelf';"))
print("done")
