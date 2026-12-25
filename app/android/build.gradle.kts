// GRKit's Android host: the NSH runtime with the app's Rust
// (build/prepared/grkit-nsh.aar, which build.py packs), the host's Java,
// and the Material 3 controls the app shows as native components (Compose).
// Build through build.py, which prepares those inputs first.

import groovy.json.JsonSlurper

plugins {
    id("com.android.application") version "9.3.1"
    id("org.jetbrains.kotlin.plugin.compose") version "2.2.21"
}

@Suppress("UNCHECKED_CAST")
val nsh = JsonSlurper().parse(file("../nsh.json")) as Map<String, Any>
val release = providers.gradleProperty("grkitRelease").isPresent
val abi = providers.gradleProperty("grkitAbi").orNull ?: "arm64-v8a"

/** A development value of the environment; a release leaves it empty. */
fun development(name: String): String =
    if (release) "" else (System.getenv(name) ?: "")

android {
    namespace = "studio.techflow.grkit"
    compileSdk = 37

    defaultConfig {
        // Not the namespace: Google Play locked that ID to a free app.
        applicationId = "studio.techflow.grkit.android"
        minSdk = 29
        targetSdk = 36
        versionCode = (providers.gradleProperty("versionCode").orNull ?: nsh["build"].toString()).toInt()
        versionName = nsh["version"].toString()
        // The ABI of the runtime: the libraries that come with Compose bring all of theirs.
        ndk { abiFilters += abi }
        buildConfigField("String", "CAMERA_URL", "\"${development("GRKIT_CAMERA_URL")}\"")
        buildConfigField("String", "RELEASE_BASE", "\"${development("GRKIT_RELEASE_BASE")}\"")
        buildConfigField("String", "DEMO_SCREEN", "\"${development("GRKIT_DEMO_SCREEN")}\"")
        buildConfigField("String", "RELEASE_PUBLIC_KEY", "\"${development("GRKIT_RELEASE_PUBLIC_KEY")}\"")
    }

    sourceSets["main"].apply {
        manifest.srcFile("build/prepared/AndroidManifest.xml")
        java.srcDirs("src")
        kotlin.srcDirs("src")
        res.srcDirs("res", "build/prepared/res")
    }

    signingConfigs {
        if (release) {
            create("release") {
                storeFile = file(System.getenv("GRKIT_ANDROID_KEYSTORE"))
                storePassword = System.getenv("GRKIT_ANDROID_KEYSTORE_PASSWORD")
                keyAlias = System.getenv("GRKIT_ANDROID_KEY_ALIAS")
                keyPassword = System.getenv("GRKIT_ANDROID_KEYSTORE_PASSWORD")
            }
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"))
            // The release keystore for a release; the debug one to try R8 locally.
            signingConfig = signingConfigs.getByName(if (release) "release" else "debug")
        }
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }

    packaging {
        // Stored, page-aligned native libraries, loaded from the APK.
        jniLibs.useLegacyPackaging = false
    }
}

dependencies {
    implementation(files("build/prepared/grkit-nsh.aar"))
    implementation(platform("androidx.compose:compose-bom:2026.09.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.0")
    // The rating dialog of Google Play.
    implementation("com.google.android.play:review:2.0.2")
}
