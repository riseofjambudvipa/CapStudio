// SPDX-License-Identifier: Apache-2.0
import java.io.File

plugins {
    id("com.android.application")
    id("dev.flutter.flutter-gradle-plugin")
}

android {
    namespace = "org.capstudio.capstudio_app"
    compileSdk = 36
    ndkVersion = flutter.ndkVersion

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        applicationId = "org.capstudio.capstudio_app"
        minSdk = 26
        targetSdk = 36
        versionCode = flutter.versionCode
        versionName = flutter.versionName

        ndk {
            abiFilters += listOf("arm64-v8a", "armeabi-v7a", "x86_64")
        }
    }

    // Android 15/16 (API 35/36) 16 KB ELF page-size compliance:
    // uncompressed aligned native .so libraries inside APK/AAB.
    packaging {
        jniLibs {
            useLegacyPackaging = false
        }
    }

    signingConfigs {
        create("release") {
            val keystorePath = System.getenv("CAPSTUDIO_KEYSTORE_PATH")
            if (!keystorePath.isNullOrBlank()) {
                storeFile = File(keystorePath)
                storePassword = System.getenv("CAPSTUDIO_KEYSTORE_PASSWORD") ?: ""
                keyAlias = System.getenv("CAPSTUDIO_KEY_ALIAS") ?: ""
                keyPassword = System.getenv("CAPSTUDIO_KEY_PASSWORD") ?: ""
            }
        }
    }

    buildTypes {
        release {
            // Release builds use CI-injected keystore via environment variables when present,
            // falling back to debug signing only for local developer verification.
            val hasReleaseKeystore = !System.getenv("CAPSTUDIO_KEYSTORE_PATH").isNullOrBlank() &&
                File(System.getenv("CAPSTUDIO_KEYSTORE_PATH")).exists()
            signingConfig = if (hasReleaseKeystore) {
                signingConfigs.getByName("release")
            } else {
                signingConfigs.getByName("debug")
            }
            isMinifyEnabled = false
            isShrinkResources = false
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

flutter {
    source = "../.."
}
