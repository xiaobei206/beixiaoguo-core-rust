# Keep only the app-owned instrumentation entry points and counter fields needed
# by the separately compiled androidTest APK. The five callback method names are
# deliberately NOT listed here; they must be retained by the shipped AAR consumer
# rules in bindings/android/beixiaoguo-core/consumer-rules.pro.
-keep class com.beixiaoguo.core.releaseaar.smoke.ReleaseAarSmokeApplication {
    public <init>();
    public void onCreate();
    public com.beixiaoguo.core.releaseaar.smoke.MinifiedReleaseHostCallbacks callbacks;
}
-keep class com.beixiaoguo.core.releaseaar.smoke.MinifiedReleaseHostCallbacks {
    public java.util.concurrent.atomic.AtomicInteger exchangeCalls;
    public java.util.concurrent.atomic.AtomicInteger signCalls;
    public java.util.concurrent.atomic.AtomicInteger registrationEncodeCalls;
    public java.util.concurrent.atomic.AtomicInteger cancelCalls;
    public java.util.concurrent.atomic.AtomicInteger closeCalls;
}

# AndroidJUnitRunner's Kotlin-based AppComponentFactoryRegistry executes in the
# minified target application's process. Keep the stdlib runtime entry points
# it resolves reflectively/from the instrumentation class loader.
-keep class kotlin.jvm.internal.** { *; }
-keep interface kotlin.jvm.functions.** { *; }

# AndroidX Test's AppComponentFactoryRegistry and runner monitor use additional
# top-level kotlin.* runtime classes (for example kotlin.LazyKt) from the target
# process. The CI-only Release consumer must retain the whole Kotlin runtime while
# the separate test APK instruments this minified target.
-keep class kotlin.** { *; }
-keep interface kotlin.** { *; }
