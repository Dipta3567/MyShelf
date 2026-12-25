# Same as env.ps1, for Git Bash. Usage:  source scripts/env.sh
# Affects only the current shell.

export pnpm_config_ignore_scripts=true
export pnpm_config_verify_deps_before_run=false

export NEXT_TELEMETRY_DISABLED=1
export DO_NOT_TRACK=1

# All tools in a folder "tools" beside this project. Without it, the tools of this PC are used.
if [ -d "$(dirname "${BASH_SOURCE[0]}")/../../tools" ]; then
  _tools_u="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../tools" && pwd)"
  _tools="$(cygpath -m "$_tools_u")"

  export JAVA_HOME="$_tools/jdk17"
  export RUSTUP_HOME="$_tools/rustup"
  export CARGO_HOME="$_tools/cargo"
  export ANDROID_HOME="$_tools/android-sdk"
  export ANDROID_SDK_ROOT="$ANDROID_HOME"
  export NDK_HOME="$ANDROID_HOME/ndk/28.2.13676358"
  export ANDROID_USER_HOME="$_tools/android-user"
  export ANDROID_AVD_HOME="$_tools/android-user/avd"

  export GRADLE_USER_HOME="$_tools/gradle"
  export npm_config_cache="$_tools/npm-cache"
  export pnpm_config_store_dir="$_tools/pnpm-store"
  export PLAYWRIGHT_BROWSERS_PATH="$_tools/playwright"


  _rest="$(printf '%s' "$PATH" | tr ':' '\n' | grep -v -i -e codeblocks -e "^$_tools_u" | paste -sd: -)"
  export PATH="$_tools_u/node:$_tools_u/pnpm:$_tools_u/cargo/bin:$_tools_u/jdk17/bin:$_tools_u/android-sdk/platform-tools:$_tools_u/android-sdk/emulator:$_rest"
fi
