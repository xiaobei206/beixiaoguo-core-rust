#include <jni.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "beixiaoguo_core.h"

#define MAX_JNI_UTF16_UNITS 65536u

static const char *INPUT_ERROR =
    "{\"ok\":false,\"error\":{\"code\":\"invalid_argument\",\"message\":\"JNI input is null, too large, or cannot be encoded as UTF-8.\"}}";

static char *copy_utf8(JNIEnv *env, jstring value) {
    if (value == NULL) {
        return NULL;
    }
    jsize length = (*env)->GetStringLength(env, value);
    if (length < 0 || (size_t)length > MAX_JNI_UTF16_UNITS) {
        return NULL;
    }
    const jchar *chars = (*env)->GetStringChars(env, value, NULL);
    if (chars == NULL) {
        return NULL;
    }

    size_t capacity = (size_t)length * 4u + 1u;
    char *output = (char *)malloc(capacity);
    if (output == NULL) {
        (*env)->ReleaseStringChars(env, value, chars);
        return NULL;
    }

    size_t out = 0;
    for (jsize index = 0; index < length; ++index) {
        uint32_t code = chars[index];
        if (code >= 0xD800u && code <= 0xDBFFu) {
            if (index + 1 >= length) {
                free(output);
                (*env)->ReleaseStringChars(env, value, chars);
                return NULL;
            }
            uint32_t low = chars[index + 1];
            if (low < 0xDC00u || low > 0xDFFFu) {
                free(output);
                (*env)->ReleaseStringChars(env, value, chars);
                return NULL;
            }
            code = 0x10000u + ((code - 0xD800u) << 10) + (low - 0xDC00u);
            ++index;
        } else if (code >= 0xDC00u && code <= 0xDFFFu) {
            free(output);
            (*env)->ReleaseStringChars(env, value, chars);
            return NULL;
        }

        if (code <= 0x7Fu) {
            output[out++] = (char)code;
        } else if (code <= 0x7FFu) {
            output[out++] = (char)(0xC0u | (code >> 6));
            output[out++] = (char)(0x80u | (code & 0x3Fu));
        } else if (code <= 0xFFFFu) {
            output[out++] = (char)(0xE0u | (code >> 12));
            output[out++] = (char)(0x80u | ((code >> 6) & 0x3Fu));
            output[out++] = (char)(0x80u | (code & 0x3Fu));
        } else {
            output[out++] = (char)(0xF0u | (code >> 18));
            output[out++] = (char)(0x80u | ((code >> 12) & 0x3Fu));
            output[out++] = (char)(0x80u | ((code >> 6) & 0x3Fu));
            output[out++] = (char)(0x80u | (code & 0x3Fu));
        }
    }
    output[out] = '\0';
    (*env)->ReleaseStringChars(env, value, chars);
    return output;
}

static jstring response_string(JNIEnv *env, char *response) {
    if (response == NULL) {
        return (*env)->NewStringUTF(env, INPUT_ERROR);
    }
    jstring result = (*env)->NewStringUTF(env, response);
    bxg_free_string(response);
    return result;
}

JNIEXPORT jstring JNICALL
Java_com_beixiaoguo_core_NativeBridge_nativeCreate(JNIEnv *env, jobject self,
                                                   jstring device_json,
                                                   jstring profile_json) {
    (void)self;
    char *device = copy_utf8(env, device_json);
    char *profile = copy_utf8(env, profile_json);
    if (device == NULL || profile == NULL) {
        free(device);
        free(profile);
        return (*env)->NewStringUTF(env, INPUT_ERROR);
    }
    char *response = bxg_client_create_json((const uint8_t *)device, strlen(device),
                                            (const uint8_t *)profile, strlen(profile));
    free(device);
    free(profile);
    return response_string(env, response);
}

JNIEXPORT jstring JNICALL
Java_com_beixiaoguo_core_NativeBridge_nativeCall(JNIEnv *env, jobject self,
                                                 jlong handle, jstring operation,
                                                 jstring arguments_json) {
    (void)self;
    char *operation_utf8 = copy_utf8(env, operation);
    char *arguments_utf8 = copy_utf8(env, arguments_json);
    if (operation_utf8 == NULL || arguments_utf8 == NULL || handle <= 0) {
        free(operation_utf8);
        free(arguments_utf8);
        return (*env)->NewStringUTF(env, INPUT_ERROR);
    }
    char *response = bxg_client_call_json((uint64_t)handle,
                                         (const uint8_t *)operation_utf8,
                                         strlen(operation_utf8),
                                         (const uint8_t *)arguments_utf8,
                                         strlen(arguments_utf8));
    free(operation_utf8);
    free(arguments_utf8);
    return response_string(env, response);
}

JNIEXPORT jstring JNICALL
Java_com_beixiaoguo_core_NativeBridge_nativeClose(JNIEnv *env, jobject self,
                                                  jlong handle, jint grace_ms) {
    (void)self;
    if (handle <= 0 || grace_ms < 0) {
        return (*env)->NewStringUTF(env, INPUT_ERROR);
    }
    return response_string(env, bxg_client_close((uint64_t)handle, (uint32_t)grace_ms));
}
