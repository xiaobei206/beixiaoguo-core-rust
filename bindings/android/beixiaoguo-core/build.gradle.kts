plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.beixiaoguo.core"
    compileSdk = 35

    defaultConfig {
        minSdk = 23
        testInstrumentationRunner = "android.test.InstrumentationTestRunner"
        // The native core is cross-compiled only for these two tested ABI targets.
        // Without this filter AGP also configures armeabi-v7a and asks CMake to link
        // a Rust library that the package script intentionally does not build.
        ndk {
            abiFilters += setOf("arm64-v8a", "x86_64")
        }
        consumerProguardFiles("consumer-rules.pro")
        externalNativeBuild {
            cmake {
                cppFlags += "-std=c11"
            }
        }
    }

    sourceSets {
        getByName("main").jniLibs.srcDir("../../../build/native/android")
    }

    externalNativeBuild {
        cmake {
            path = file("src/main/cpp/CMakeLists.txt")
            version = "3.22.1"
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    packaging {
        jniLibs {
            useLegacyPackaging = false
        }
    }
}
