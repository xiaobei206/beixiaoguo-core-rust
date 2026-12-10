package com.beixiaoguo.core.releaseaar.smoke

import android.app.Application
import android.util.Base64
import android.util.Log
import com.beixiaoguo.core.BeixiaoguoHostCallbacks
import org.json.JSONArray
import org.json.JSONObject
import java.util.concurrent.atomic.AtomicInteger

class ReleaseAarSmokeApplication : Application() {
    // The manifest-owned Application retains this concrete app-owned adapter in the
    // minified target APK. Native code intentionally discovers its virtual methods
    // only through JNI GetMethodID, not Java/Kotlin call sites.
    @JvmField
    val callbacks = MinifiedReleaseHostCallbacks()

    override fun onCreate() {
        super.onCreate()
        Log.i("BeixiaoguoR8Smoke", "JNI callback adapter retained: ${callbacks.javaClass.name}")
    }
}

class MinifiedReleaseHostCallbacks : BeixiaoguoHostCallbacks {
    @JvmField
    val exchangeCalls = AtomicInteger()
    @JvmField
    val signCalls = AtomicInteger()
    @JvmField
    val registrationEncodeCalls = AtomicInteger()
    @JvmField
    val cancelCalls = AtomicInteger()
    @JvmField
    val closeCalls = AtomicInteger()

    override fun exchange(requestJSON: String): String {
        exchangeCalls.incrementAndGet()
        val request = JSONObject(requestJSON)
        val url = request.optString("url")
        val responseBody = when {
            url.contains("/service/2/device_register/") -> REGISTRATION_RESPONSE
            url.contains("/service/2/app_alert_check/") -> "{}"
            else -> SEARCH_RESPONSE
        }
        return JSONObject()
            .put("status", 200)
            .put("final_url", url)
            .put("headers", JSONArray())
            .put("body_base64", encodeBase64(responseBody))
            .toString()
    }

    override fun sign(signingJSON: String): String {
        signCalls.incrementAndGet()
        val request = JSONObject(signingJSON)
        return JSONObject()
            .put("url", request.getString("url"))
            .put("headers", JSONArray())
            .toString()
    }

    override fun registrationEncode(encodingJSON: String): String {
        registrationEncodeCalls.incrementAndGet()
        return if (JSONObject(encodingJSON).optString("operation") == "x_ss_stub") {
            JSONObject().put("x_ss_stub", "A".repeat(32)).toString()
        } else {
            JSONObject().put("body_base64", encodeBase64("synthetic-registration-envelope")).toString()
        }
    }

    override fun cancelAll() {
        cancelCalls.incrementAndGet()
    }

    override fun close() {
        closeCalls.incrementAndGet()
    }

    private fun encodeBase64(value: String): String =
        Base64.encodeToString(value.toByteArray(Charsets.UTF_8), Base64.NO_WRAP)

    private companion object {
        const val REGISTRATION_RESPONSE =
            """{"device_id_str":"7100000000000011","install_id_str":"7200000000000022","klink_egdi":"synthetic-egdi"}"""
        const val SEARCH_RESPONSE = """{"code":"0","search_tabs":[]}"""
    }
}
