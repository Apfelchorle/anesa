#!/usr/bin/env bash
# Adjusts the project made by `tauri android init`. Run from the repository root.
set -euo pipefail

app=src-tauri/gen/android/app
gradle="$app/build.gradle.kts"

# The app streams video from its own server over http://localhost.
cleartext='manifestPlaceholders["usesCleartextTraffic"]'
grep -qF "$cleartext = \"false\"" "$gradle"
sed -i 's/\(manifestPlaceholders\["usesCleartextTraffic"\] = \)"false"/\1"true"/' "$gradle"

# Java half of the TLS certificate verifier. Its version follows Cargo.lock.
version=$(grep -A1 '^name = "rustls-platform-verifier-android"$' src-tauri/Cargo.lock | sed -n 's/^version = "\(.*\)"$/\1/p')
test -n "$version"
cat >> "$gradle" <<GRADLE

repositories {
    maven { url = uri("https://github.com/rustls/rustls-platform-verifier/raw/maven-archive/android-release-support/maven/") }
}

dependencies {
    implementation("org.rustls:rustls-platform-verifier:$version@aar")
}
GRADLE
echo '-keep, includedescriptorclasses class org.rustls.platformverifier.** { *; }' > "$app/rustls.pro"
echo '-keepclasseswithmembers class com.github.apfelchorle.anesa.MainActivity { native <methods>; }' >> "$app/rustls.pro"

cp src-tauri/android/MainActivity.kt "$app/src/main/java/com/github/apfelchorle/anesa/MainActivity.kt"
