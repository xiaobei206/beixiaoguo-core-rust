package com.beixiaoguo.core.releaseaar.smoke

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import com.beixiaoguo.core.BeixiaoguoClient
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class ReleaseAarSmokeTest {
    @Test
    fun exactReleaseAarExportsAbiAndRunsCreateProfileAndClose() {
        assertEquals(1L, BeixiaoguoClient.ABI_VERSION)
        val client = BeixiaoguoClient.newClient(DEVICE_JSON)
        try {
            val profile = JSONObject(client.profileJSON())
            assertEquals(1, profile.optInt("schema_version"))
            assertEquals(
                "Synthetic",
                profile.getJSONObject("device").optString("brand")
            )
        } finally {
            client.close()
        }
    }

    @Test
    fun minifiedReleaseConsumerPreservesAndInvokesEveryJniHostCallback() {
        val app = InstrumentationRegistry.getInstrumentation().targetContext
            .applicationContext as ReleaseAarSmokeApplication
        val callbacks = app.callbacks

        val methodNames = callbacks.javaClass.methods.map { it.name }.toSet()
        listOf("exchange", "sign", "registrationEncode", "cancelAll", "close").forEach { name ->
            assertTrue("R8 renamed or removed JNI callback method: $name", name in methodNames)
        }

        val client = BeixiaoguoClient.newClient(DEVICE_JSON, hostCallbacks = callbacks)
        try {
            client.ensureActiveDevice()
            client.searchCatalog("r8-callback-smoke", "", 10)
        } finally {
            client.close()
        }

        assertTrue("JNI exchange callback was not reached", callbacks.exchangeCalls.get() >= 3)
        assertTrue("JNI sign callback was not reached", callbacks.signCalls.get() >= 1)
        assertTrue("JNI registrationEncode callback was not reached", callbacks.registrationEncodeCalls.get() >= 2)
        assertTrue("JNI cancelAll callback was not reached", callbacks.cancelCalls.get() >= 1)
        assertEquals("JNI close callback was not reached exactly once", 1, callbacks.closeCalls.get())
    }

    private companion object {
        const val DEVICE_JSON =
            """{"brand":"Synthetic","model":"M7-Minified-Release-AAR","os_version":"15","os_api":35,"build":"M7-R8-RELEASE-SMOKE","resolution":"2400*1080","dpi":420,"channel":"ci"}"""
    }
}
