package com.beixiaoguo.core.releaseaar.smoke

import androidx.test.ext.junit.runners.AndroidJUnit4
import com.beixiaoguo.core.BeixiaoguoClient
import org.json.JSONObject
import org.junit.Assert.assertEquals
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

    private companion object {
        const val DEVICE_JSON =
            """{"brand":"Synthetic","model":"M7-Release-AAR","os_version":"15","os_api":35,"build":"M7-RELEASE-SMOKE","resolution":"2400*1080","dpi":420,"channel":"ci"}"""
    }
}
