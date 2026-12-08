# The minified instrumentation APK is separate from the target app APK.
# AndroidX Test's monitor creates Kotlin lambdas before any test method executes.
# Keep their stdlib superclass and function interfaces in the test APK.
-keep class kotlin.jvm.internal.** { *; }
-keep interface kotlin.jvm.functions.** { *; }
