-keep class com.beixiaoguo.core.NativeBridge { *; }
-keep class com.beixiaoguo.core.BeixiaoguoClient { *; }

# JNI resolves these app-owned callback methods by literal name and descriptor
# through GetMethodID. Native upcalls are invisible to R8's call-graph analysis.
-keep interface com.beixiaoguo.core.BeixiaoguoHostCallbacks {
    public java.lang.String exchange(java.lang.String);
    public java.lang.String sign(java.lang.String);
    public java.lang.String registrationEncode(java.lang.String);
    public void cancelAll();
    public void close();
}
-keepclassmembers class * implements com.beixiaoguo.core.BeixiaoguoHostCallbacks {
    public java.lang.String exchange(java.lang.String);
    public java.lang.String sign(java.lang.String);
    public java.lang.String registrationEncode(java.lang.String);
    public void cancelAll();
    public void close();
}
