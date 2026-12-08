plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.beixiaoguo.core.releaseaar.smoke"
    compileSdk = 35
    testBuildType = "release"

    defaultConfig {
        applicationId = "com.beixiaoguo.core.releaseaar.smoke"
        minSdk = 23
        targetSdk = 35
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    buildTypes {
        getByName("release") {
            isMinifyEnabled = true
            // This is a CI-only consumer application, not a distributable product.
            // connectedReleaseAndroidTest must install its minified target APK on the
            // emulator, so sign it with AGP's ephemeral debug key rather than producing
            // the unsigned release APK. The library AAR remains unsigned and unchanged.
            signingConfig = signingConfigs.getByName("debug")
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
            // The instrumentation APK is a separate minified artifact. Preserve the
            // Kotlin runtime classes used by AndroidX Test's monitor during runner startup.
            testProguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "test-proguard-rules.pro"
            )
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }
}

dependencies {
    // This is the exact Release AAR produced by build-aar.sh in the same workflow job.
    implementation(files("../beixiaoguo-core/build/outputs/aar/beixiaoguo-core-release.aar"))
    androidTestImplementation("androidx.test:runner:1.6.2")
    androidTestImplementation("androidx.test.ext:junit:1.2.1")
    // The separately packaged/minified androidTest APK must carry Kotlin runtime classes
    // used while AndroidJUnitRunner initializes; the target app's runtime is not a substitute.
    androidTestRuntimeOnly("org.jetbrains.kotlin:kotlin-stdlib:2.0.21")
    // AndroidX Test references these runtime-visible annotation types during the minified test APK pass.
    // Pin the Apache-2.0 annotation artifact instead of suppressing R8 missing-class diagnostics.
    androidTestImplementation("com.google.errorprone:error_prone_annotations:2.53.0")
}
