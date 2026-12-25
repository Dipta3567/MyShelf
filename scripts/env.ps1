# Sets up the MyShelf build tools for THIS PowerShell window only.
# Nothing is written to Windows settings. Usage (note the dot and the space):
#   . .\scripts\env.ps1
# It expects all tools in a folder "tools" beside this project. Without it, the tools of this PC are used.

# Packages may not run their own install scripts.
$env:pnpm_config_ignore_scripts = 'true'
# Do not let "pnpm run" silently reinstall packages.
$env:pnpm_config_verify_deps_before_run = 'false'

# No usage reports from the build tools.
$env:NEXT_TELEMETRY_DISABLED = '1'
$env:DO_NOT_TRACK = '1'

$folder = Join-Path $PSScriptRoot '..\..\tools'
if (-not (Test-Path $folder)) { return }
$tools = (Resolve-Path $folder).Path

# Node, pnpm, Java, Rust and Android all live in the project's tools folder.
$env:JAVA_HOME = "$tools\jdk17"
$env:RUSTUP_HOME = "$tools\rustup"
$env:CARGO_HOME = "$tools\cargo"
$env:ANDROID_HOME = "$tools\android-sdk"
$env:ANDROID_SDK_ROOT = $env:ANDROID_HOME
$env:NDK_HOME = "$tools\android-sdk\ndk\28.2.13676358"
$env:ANDROID_USER_HOME = "$tools\android-user"
$env:ANDROID_AVD_HOME = "$tools\android-user\avd"

# Keep download caches inside the project as well.
$env:GRADLE_USER_HOME = "$tools\gradle"
$env:npm_config_cache = "$tools\npm-cache"
$env:pnpm_config_store_dir = "$tools\pnpm-store"
$env:PLAYWRIGHT_BROWSERS_PATH = "$tools\playwright"

# CodeBlocks has its own older clang and cmake, which could be picked up by mistake.
$rest = ($env:Path -split ';' | Where-Object { $_ -and $_ -notlike '*CodeBlocks*' -and $_ -notlike "$tools*" }) -join ';'
$env:Path = @("$tools\node", "$tools\pnpm", "$tools\cargo\bin", "$tools\jdk17\bin",
    "$tools\android-sdk\platform-tools", "$tools\android-sdk\emulator", $rest) -join ';'
