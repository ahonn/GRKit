#!/usr/bin/env python3
"""Build GRKit's Android APK: the app's NSH runtime, with the Android host
(the camera bridge and the Material 3 controls, Compose), through Gradle.

1. `nsh package` builds the runtime APK: libnsh.so with the app's Rust,
   and the assets.
2. This script packs GRKit's own Android library from it,
   build/prepared/grkit-nsh.aar. The generic nsh.aar of the NSH
   distribution holds the generic runtime, without the app's Rust.
3. Gradle builds the APK from the library and the host's sources
   (build.gradle.kts): R8 and a release keystore for a release, the debug
   build otherwise.
"""

import argparse
import json
import os
import re
import shutil
import subprocess
import tomllib
import zipfile
from pathlib import Path
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[1]
ANDROID = ROOT / "android"
BRAND = ROOT.parent / "resources/brand/app/android"
PREPARED = ANDROID / "build/prepared"

# libnsh.so finds the NSH runtime, rustls' verifier and GRKit's host classes
# (CameraBridge and the native methods of MainActivity) by name over JNI.
KEEP_RULES = """\
-keep class com.longbridge.nsh.** { *; }
-keep class org.rustls.platformverifier.** { *; }
-keep class studio.techflow.grkit.** { *; }
"""

DEVELOPMENT_ENV = ("GRKIT_DEMO", "GRKIT_CAMERA_URL", "GRKIT_DEMO_SCREEN", "GRKIT_RELEASE_BASE")


def run(*args, **kwargs):
    subprocess.run([str(arg) for arg in args], check=True, **kwargs)


def package_runtime(abi: str, release: bool, out: Path) -> Path:
    """`nsh package`: the runtime APK, with the app's Rust."""
    metadata = json.loads((ROOT / "nsh.json").read_text())
    # A development variable makes the Rust build compile the demo camera
    # (build.rs), which a release leaves out.
    env = {key: value for key, value in os.environ.items() if not (release and key in DEVELOPMENT_ENV)}

    def package():
        run("nsh", "package", ROOT, "--target", "android", "--abi", abi, "--out", out, env=env)

    # NSH fetches only from the hosts of nsh.json. A development build also
    # reaches the hosts of its overrides, such as a local release fixture:
    # nsh.json lists them while the runtime builds.
    manifest = ROOT / "nsh.json"
    listed = metadata["capabilities"]["network"]["hosts"]
    extra = [] if release else sorted({
        host for name in ("GRKIT_RELEASE_BASE", "GRKIT_CAMERA_URL")
        if (host := urlparse(os.environ.get(name, "")).hostname) and host not in listed})
    if extra:
        original = manifest.read_text()
        development = json.loads(original)
        development["capabilities"]["network"]["hosts"] = listed + extra
        manifest.write_text(json.dumps(development, indent=2) + "\n")
        try:
            package()
        finally:
            manifest.write_text(original)
    else:
        package()
    return out / (metadata["name"] + ".apk")


def nsh_java_sources() -> Path:
    """The java/ folder of the nsh-platform-android crate that the runtime
    was built with: the version that the lock file of the workspace `nsh
    package` generates (.nsh/rust-describe) pins, in Cargo's registry
    sources. The Java side must match libnsh.so: they find each other by
    name over JNI."""
    lock = ROOT / ".nsh/rust-describe/Cargo.lock"
    if not lock.exists():
        raise SystemExit(f"Run `nsh package --target android` first: {lock.relative_to(ROOT)} pins the runtime.")
    packages = tomllib.loads(lock.read_text())["package"]
    versions = {p["version"] for p in packages if p["name"] == "nsh-platform-android"}
    if len(versions) != 1:
        raise SystemExit(f"Expected one nsh-platform-android in {lock}, found {sorted(versions)}.")
    version = versions.pop()
    cargo_home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    for java in sorted((cargo_home / "registry/src").glob(f"*/nsh-platform-android-{version}/java")):
        return java
    raise SystemExit(f"nsh-platform-android {version} is not in Cargo's registry sources.")


def prepare(runtime: Path, sdk: Path, java_bin: Path):
    """The inputs of the Gradle build, in build/prepared: GRKit's Android
    library, the launcher icon resources and the manifest."""
    if PREPARED.exists():
        shutil.rmtree(PREPARED)
    aar = PREPARED / "aar"
    (aar / "jni").mkdir(parents=True)

    # classes.jar: NSH's Java runtime, against the newest platform installed.
    platforms = [p for p in (sdk / "platforms").glob("android-*") if (p / "android.jar").exists()]
    if not platforms:
        raise SystemExit(f"No Android platform in {sdk / 'platforms'}.")
    # A name is the API level, with a minor version ("android-36.1") or an
    # SDK extension ("android-35-ext15") after it.
    android_jar = max(platforms, key=lambda p: [int(n) for n in re.findall(r"\d+", p.name)]) / "android.jar"
    classes = PREPARED / "nsh-classes"
    classes.mkdir()
    run(java_bin / "javac", "--release", "8", "-nowarn", "-cp", android_jar, "-d", classes,
        *sorted(nsh_java_sources().rglob("*.java")))
    run(java_bin / "jar", "cf", aar / "classes.jar", "-C", classes, ".")

    # jni/<abi>/libnsh.so and assets/: from the runtime APK.
    with zipfile.ZipFile(runtime) as apk:
        for name in apk.namelist():
            if name.startswith("lib/") and name.endswith(".so"):
                target = aar / "jni" / Path(name).relative_to("lib")
            elif name.startswith("assets/"):
                target = aar / name
            else:
                continue
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(apk.read(name))
    (aar / "AndroidManifest.xml").write_text(
        '<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="com.longbridge.nsh">\n'
        '    <uses-sdk android:minSdkVersion="29" />\n'
        '</manifest>\n')
    (aar / "R.txt").write_text("")
    (aar / "proguard.txt").write_text(KEEP_RULES)
    with zipfile.ZipFile(PREPARED / "grkit-nsh.aar", "w", zipfile.ZIP_DEFLATED) as out:
        for path in sorted(aar.rglob("*")):
            if path.is_file():
                out.write(path, path.relative_to(aar))
    shutil.rmtree(aar)
    shutil.rmtree(classes)

    # The launcher icon: the adaptive layers that resources/brand/build.py
    # draws (432 px: 108 dp at xxxhdpi), so the app keeps no copy of them.
    # The light layers are the default; the dark ones are the night resources.
    res = PREPARED / "res"
    for folder in ("mipmap-xxxhdpi", "mipmap-night-xxxhdpi", "mipmap-anydpi"):
        (res / folder).mkdir(parents=True)
    for appearance, folder in (("light", "mipmap-xxxhdpi"), ("dark", "mipmap-night-xxxhdpi")):
        for layer in ("foreground", "background"):
            shutil.copyfile(BRAND / appearance / f"{layer}.png", res / folder / f"ic_launcher_{layer}.png")
    shutil.copyfile(BRAND / "monochrome.png", res / "mipmap-xxxhdpi" / "ic_launcher_monochrome.png")
    (res / "mipmap-anydpi" / "ic_launcher.xml").write_text(
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        ' <background android:drawable="@mipmap/ic_launcher_background"/>\n'
        ' <foreground android:drawable="@mipmap/ic_launcher_foreground"/>\n'
        ' <monochrome android:drawable="@mipmap/ic_launcher_monochrome"/>\n'
        '</adaptive-icon>\n')

    # Gradle takes the package from `namespace`, not from the manifest.
    manifest = (ANDROID / "AndroidManifest.xml").read_text()
    (PREPARED / "AndroidManifest.xml").write_text(manifest.replace(' package="studio.techflow.grkit"', ""))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--abi", choices=["arm64-v8a", "armeabi-v7a", "x86_64"], default="arm64-v8a")
    parser.add_argument("--release", action="store_true", help="Disable development overrides; requires release signing environment")
    parser.add_argument("--runtime-apk", type=Path, help="Reuse a freshly built NSH APK instead of rebuilding Rust")
    parser.add_argument("--install", action="store_true")
    parser.add_argument("--bundle", action="store_true", help="Also build the Android App Bundle (GRKit.aab) that Google Play takes")
    parser.add_argument("--version-code", type=int, help="Version code of the APK (default: nsh.json build); must grow with every release")
    args = parser.parse_args()
    if args.release and "GRKIT_RELEASE_PUBLIC_KEY" in os.environ:
        raise SystemExit("GRKIT_RELEASE_PUBLIC_KEY is only allowed in development builds.")
    if args.release and not all(os.environ.get(name) for name in (
            "GRKIT_ANDROID_KEYSTORE", "GRKIT_ANDROID_KEY_ALIAS", "GRKIT_ANDROID_KEYSTORE_PASSWORD")):
        raise SystemExit("Release signing needs GRKIT_ANDROID_KEYSTORE, GRKIT_ANDROID_KEY_ALIAS and GRKIT_ANDROID_KEYSTORE_PASSWORD.")
    sdk = Path(os.environ.get("ANDROID_HOME", os.environ.get("ANDROID_SDK_ROOT", Path.home() / "Library/Android/sdk")))
    java_home = os.environ.get("JAVA_HOME")
    if not java_home:
        raise SystemExit("Set JAVA_HOME to a JDK 17 or newer before building.")
    java_bin = Path(java_home) / "bin"
    out = ROOT / ".nsh/out/android"
    out.mkdir(parents=True, exist_ok=True)

    runtime = args.runtime_apk or package_runtime(args.abi, args.release, out / "runtime")
    prepare(runtime, sdk, java_bin)

    variant = "release" if args.release else "debug"
    gradle = [ANDROID / "gradlew", "--project-dir", ANDROID, f"assemble{variant.capitalize()}", f"-PgrkitAbi={args.abi}"]
    if args.bundle:
        gradle.append(f"bundle{variant.capitalize()}")
    if args.version_code:
        gradle.append(f"-PversionCode={args.version_code}")
    if args.release:
        gradle.append("-PgrkitRelease")
    env = {**os.environ, "ANDROID_HOME": str(sdk)}
    if args.release:
        env = {key: value for key, value in env.items() if key not in DEVELOPMENT_ENV}
    run(*gradle, env=env)

    final = out / "GRKit.apk"
    shutil.copyfile(ANDROID / f"build/outputs/apk/{variant}/grkit-android-{variant}.apk", final)
    if args.bundle:
        bundle = out / "GRKit.aab"
        shutil.copyfile(ANDROID / f"build/outputs/bundle/{variant}/grkit-android-{variant}.aab", bundle)
        print(bundle)
    if args.install:
        adb = sdk / "platform-tools/adb"
        run(adb, "install", "--no-incremental", "-r", final)
        run(adb, "shell", "am", "start", "-n", "studio.techflow.grkit.android/studio.techflow.grkit.MainActivity")
    print(final)


if __name__ == "__main__":
    main()
