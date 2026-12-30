# Cairn

Cairn is a power-user file manager for Android.

Source-available under MIT + No Capture (MITNC-1.1). See [LICENSE](LICENSE).

## Current state

This is the first skeleton of the app:

- **Android app** (`app/`): one `Activity` built with framework Views. It has a
  read-only path bar, a single-pane directory list with 60dp rows (name plus
  size/date, folder and file icons), and a 56dp bottom action bar with Search,
  New, Sort, and More buttons (each shows a toast). Tapping a folder opens it;
  Back returns to the parent folder. The theme is dark with one accent color,
  `minSdk` is 26, and only `arm64-v8a` native code is packaged.
- **Rust core** (`core/`): crate `cairn-core` (`cdylib` + `rlib`) providing
  directory listing, recursive walking, and an in-memory filename index with
  case-insensitive substring search. JNI exports in `core/src/jni_bridge.rs`
  back `NativeCore.listDir` and `NativeCore.search`. The app lists directories
  through JNI when `libcairn_core.so` is present and falls back to a Kotlin
  `File`-based lister otherwise.
- **Native library**: `app/src/main/jniLibs/arm64-v8a/libcairn_core.so`,
  cross-compiled for `aarch64-linux-android` (API 26).

## Build

Prerequisites:

- JDK 17
- Android SDK with `platforms;android-35`, `build-tools;35.0.0`, and
  `platform-tools`
- Rust with the `aarch64-linux-android` target
- Zig 0.14.1 (used as the cross-linker; `ZIG` or `PATH` must point to it)

### 1. Test the Rust core

```sh
cd core
cargo test
```

### 2. Cross-compile the native library

`core/.cargo/config.toml` selects `core/scripts/zig-cc` as the linker for
`aarch64-linux-android`. It invokes `zig cc -target aarch64-linux-android.26`
and links against stub `libc.so`, `libm.so`, and `libdl.so` so no NDK is
required.

```sh
rustup target add aarch64-linux-android
export PATH="/path/to/zig:$PATH"   # Zig 0.14.1, or set ZIG=/path/to/zig
cargo build --release --target aarch64-linux-android
cp target/aarch64-linux-android/release/libcairn_core.so \
   ../app/src/main/jniLibs/arm64-v8a/libcairn_core.so
```

### 3. Build the debug APK

Point Gradle at the SDK, either with `ANDROID_HOME` or with `sdk.dir` in
`local.properties`:

```sh
cd ..
export JAVA_HOME=/path/to/jdk-17
export ANDROID_HOME=/path/to/android-sdk
./gradlew assembleDebug
```

The APK is written to `app/build/outputs/apk/debug/app-debug.apk`.
