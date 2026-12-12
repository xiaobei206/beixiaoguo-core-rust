#include <jni.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include "beixiaoguo_core.h"

#define MAX_JNI_UTF16_UNITS 65536u
#define MAX_JNI_UTF8_BYTES 65536u
#define MAX_JNI_OPERATION_UTF16_UNITS (2u * 1024u * 1024u)
#define MAX_JNI_OPERATION_UTF8_BYTES (2u * 1024u * 1024u)

static const char *INPUT_ERROR =
    "{\"ok\":false,\"error\":{\"code\":\"invalid_argument\",\"message\":\"JNI input is null, too large, or cannot be encoded as UTF-8.\"}}";

/* Advance one UTF-16 code unit (or surrogate pair), rejecting invalid UTF-16
 * and embedded NUL because the C ABI accepts explicit lengths but this JNI
 * bridge deliberately passes NUL-terminated buffers to it. */
static int next_codepoint(const jchar *chars, jsize length, jsize *index,
                          uint32_t *codepoint) {
    uint32_t code = chars[*index];
    if (code == 0u) {
        return 0;
    }
    if (code >= 0xD800u && code <= 0xDBFFu) {
        if (*index + 1 >= length) {
            return 0;
        }
        uint32_t low = chars[*index + 1];
        if (low < 0xDC00u || low > 0xDFFFu) {
            return 0;
        }
        code = 0x10000u + ((code - 0xD800u) << 10) + (low - 0xDC00u);
        ++(*index);
    } else if (code >= 0xDC00u && code <= 0xDFFFu) {
        return 0;
    }
    *codepoint = code;
    return 1;
}

static size_t utf8_width(uint32_t code) {
    if (code <= 0x7Fu) {
        return 1u;
    }
    if (code <= 0x7FFu) {
        return 2u;
    }
    if (code <= 0xFFFFu) {
        return 3u;
    }
    return 4u;
}

static char *copy_utf8_with_limit(JNIEnv *env, jstring value,
                                  size_t max_utf16_units, size_t max_utf8_bytes) {
    if (value == NULL) {
        return NULL;
    }
    jsize length = (*env)->GetStringLength(env, value);
    if (length < 0 || (size_t)length > max_utf16_units) {
        return NULL;
    }
    const jchar *chars = (*env)->GetStringChars(env, value, NULL);
    if (chars == NULL) {
        return NULL;
    }

    /* Validate the entire UTF-16 input and compute its UTF-8 byte length
     * before allocating, using the caller-specific hard bound. */
    size_t utf8_bytes = 0u;
    for (jsize index = 0; index < length; ++index) {
        uint32_t code = 0u;
        if (!next_codepoint(chars, length, &index, &code)) {
            (*env)->ReleaseStringChars(env, value, chars);
            return NULL;
        }
        size_t width = utf8_width(code);
        if (width > max_utf8_bytes - utf8_bytes) {
            (*env)->ReleaseStringChars(env, value, chars);
            return NULL;
        }
        utf8_bytes += width;
    }

    char *output = (char *)malloc(utf8_bytes + 1u);
    if (output == NULL) {
        (*env)->ReleaseStringChars(env, value, chars);
        return NULL;
    }

    size_t out = 0u;
    for (jsize index = 0; index < length; ++index) {
        uint32_t code = 0u;
        /* The first pass validated every code unit. Retain a defensive check
         * so any unexpected failure still frees and releases all resources. */
        if (!next_codepoint(chars, length, &index, &code)) {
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

static char *copy_utf8(JNIEnv *env, jstring value) {
    return copy_utf8_with_limit(env, value, MAX_JNI_UTF16_UNITS, MAX_JNI_UTF8_BYTES);
}

static jstring response_string(JNIEnv *env, char *response) {
    if (response == NULL) {
        return (*env)->NewStringUTF(env, INPUT_ERROR);
    }
    jstring result = (*env)->NewStringUTF(env, response);
    bxg_free_string(response);
    return result;
}


#define MAX_HOST_INPUT_BYTES (3u * 1024u * 1024u)
#define MAX_HOST_OUTPUT_BYTES (12u * 1024u * 1024u)

typedef struct {
    JavaVM *vm;
    jobject adapter;
    jmethodID exchange_method;
    jmethodID sign_method;
    jmethodID registration_method;
    jmethodID cancel_method;
    jmethodID close_method;
} HostContext;

static JNIEnv *host_get_env(HostContext *host, int *attached) {
    JNIEnv *env = NULL;
    *attached = 0;
    if (host == NULL || host->vm == NULL) {
        return NULL;
    }
    jint state = (*host->vm)->GetEnv(host->vm, (void **)&env, JNI_VERSION_1_6);
    if (state == JNI_OK) {
        return env;
    }
    if (state != JNI_EDETACHED ||
        (*host->vm)->AttachCurrentThread(host->vm, &env, NULL) != JNI_OK) {
        return NULL;
    }
    *attached = 1;
    return env;
}

static void host_detach_if_needed(HostContext *host, int attached) {
    if (host != NULL && attached) {
        (void)(*host->vm)->DetachCurrentThread(host->vm);
    }
}

static int next_output_codepoint(const jchar *chars, jsize length, jsize *index,
                                 uint32_t *codepoint) {
    uint32_t code = chars[*index];
    if (code >= 0xD800u && code <= 0xDBFFu) {
        if (*index + 1 >= length) {
            return 0;
        }
        uint32_t low = chars[*index + 1];
        if (low < 0xDC00u || low > 0xDFFFu) {
            return 0;
        }
        code = 0x10000u + ((code - 0xD800u) << 10) + (low - 0xDC00u);
        ++(*index);
    } else if (code >= 0xDC00u && code <= 0xDFFFu) {
        return 0;
    }
    *codepoint = code;
    return 1;
}

static size_t output_codepoint_width(uint32_t code) {
    if (code <= 0x7Fu) return 1u;
    if (code <= 0x7FFu) return 2u;
    if (code <= 0xFFFFu) return 3u;
    return 4u;
}

static int write_java_string(JNIEnv *env, jstring value, uint8_t *output,
                             size_t capacity, size_t *output_len) {
    if (value == NULL || output == NULL || output_len == NULL) return 1;
    jsize length = (*env)->GetStringLength(env, value);
    if (length < 0 || (size_t)length > MAX_HOST_OUTPUT_BYTES) return 4;
    const jchar *chars = (*env)->GetStringChars(env, value, NULL);
    if (chars == NULL) return 6;

    size_t encoded_length = 0u;
    for (jsize i = 0; i < length; ++i) {
        uint32_t code = 0u;
        if (!next_output_codepoint(chars, length, &i, &code)) {
            (*env)->ReleaseStringChars(env, value, chars);
            return 6;
        }
        size_t width = output_codepoint_width(code);
        if (width > MAX_HOST_OUTPUT_BYTES - encoded_length) {
            (*env)->ReleaseStringChars(env, value, chars);
            return 4;
        }
        encoded_length += width;
    }
    if (encoded_length > capacity) {
        (*env)->ReleaseStringChars(env, value, chars);
        return 4;
    }

    size_t out = 0u;
    for (jsize i = 0; i < length; ++i) {
        uint32_t code = 0u;
        if (!next_output_codepoint(chars, length, &i, &code)) {
            (*env)->ReleaseStringChars(env, value, chars);
            return 6;
        }
        if (code <= 0x7Fu) {
            output[out++] = (uint8_t)code;
        } else if (code <= 0x7FFu) {
            output[out++] = (uint8_t)(0xC0u | (code >> 6));
            output[out++] = (uint8_t)(0x80u | (code & 0x3Fu));
        } else if (code <= 0xFFFFu) {
            output[out++] = (uint8_t)(0xE0u | (code >> 12));
            output[out++] = (uint8_t)(0x80u | ((code >> 6) & 0x3Fu));
            output[out++] = (uint8_t)(0x80u | (code & 0x3Fu));
        } else {
            output[out++] = (uint8_t)(0xF0u | (code >> 18));
            output[out++] = (uint8_t)(0x80u | ((code >> 12) & 0x3Fu));
            output[out++] = (uint8_t)(0x80u | ((code >> 6) & 0x3Fu));
            output[out++] = (uint8_t)(0x80u | (code & 0x3Fu));
        }
    }
    (*env)->ReleaseStringChars(env, value, chars);
    *output_len = out;
    return 0;
}

static int host_json_call(void *opaque, const uint8_t *input, size_t input_len,
                          uint8_t *output, size_t output_capacity,
                          size_t *output_len, jmethodID method) {
    HostContext *host = (HostContext *)opaque;
    if (method == NULL) return 1; /* Optional host override is unavailable. */
    if (host == NULL || input == NULL || input_len > MAX_HOST_INPUT_BYTES ||
        output == NULL || output_len == NULL || output_capacity == 0u ||
        output_capacity > MAX_HOST_OUTPUT_BYTES) {
        return 4;
    }
    char *terminated = (char *)malloc(input_len + 1u);
    if (terminated == NULL) return 6;
    for (size_t i = 0u; i < input_len; ++i) {
        /* Rust passes ASCII-escaped JSON to callbacks. Reject any non-ASCII byte
         * rather than misdecode a potentially malformed NewStringUTF input. */
        if (input[i] == 0u || input[i] > 0x7Fu) {
            free(terminated);
            return 6;
        }
        terminated[i] = (char)input[i];
    }
    terminated[input_len] = '\0';

    int attached = 0;
    JNIEnv *env = host_get_env(host, &attached);
    if (env == NULL) {
        free(terminated);
        return 6;
    }
    jstring request = (*env)->NewStringUTF(env, terminated);
    free(terminated);
    if (request == NULL || (*env)->ExceptionCheck(env)) {
        if ((*env)->ExceptionCheck(env)) (*env)->ExceptionClear(env);
        if (request != NULL) (*env)->DeleteLocalRef(env, request);
        host_detach_if_needed(host, attached);
        return 6;
    }
    jstring result = (jstring)(*env)->CallObjectMethod(env, host->adapter, method, request);
    (*env)->DeleteLocalRef(env, request);
    if ((*env)->ExceptionCheck(env)) {
        (*env)->ExceptionClear(env);
        if (result != NULL) (*env)->DeleteLocalRef(env, result);
        host_detach_if_needed(host, attached);
        return 6;
    }
    int code = result == NULL ? 1 : write_java_string(env, result, output, output_capacity, output_len);
    if (result != NULL) (*env)->DeleteLocalRef(env, result);
    host_detach_if_needed(host, attached);
    return code;
}

static int32_t host_exchange(void *context, const uint8_t *input, size_t input_len,
                             uint8_t *output, size_t output_capacity, size_t *output_len) {
    HostContext *host = (HostContext *)context;
    return host_json_call(context, input, input_len, output, output_capacity,
                          output_len, host == NULL ? NULL : host->exchange_method);
}
static int32_t host_sign(void *context, const uint8_t *input, size_t input_len,
                         uint8_t *output, size_t output_capacity, size_t *output_len) {
    HostContext *host = (HostContext *)context;
    return host_json_call(context, input, input_len, output, output_capacity,
                          output_len, host == NULL ? NULL : host->sign_method);
}
static int32_t host_registration(void *context, const uint8_t *input, size_t input_len,
                                 uint8_t *output, size_t output_capacity, size_t *output_len) {
    HostContext *host = (HostContext *)context;
    return host_json_call(context, input, input_len, output, output_capacity,
                          output_len, host == NULL ? NULL : host->registration_method);
}

static void host_void_call(void *opaque, jmethodID method, int release_context) {
    HostContext *host = (HostContext *)opaque;
    if (host == NULL) return;
    int attached = 0;
    JNIEnv *env = host_get_env(host, &attached);
    if (env != NULL) {
        if (method != NULL) {
            (*env)->CallVoidMethod(env, host->adapter, method);
            if ((*env)->ExceptionCheck(env)) (*env)->ExceptionClear(env);
        }
        if (release_context && host->adapter != NULL) {
            (*env)->DeleteGlobalRef(env, host->adapter);
            host->adapter = NULL;
        }
        host_detach_if_needed(host, attached);
    }
    if (release_context) free(host);
}
static void host_cancel_all(void *context) {
    HostContext *host = (HostContext *)context;
    host_void_call(context, host == NULL ? NULL : host->cancel_method, 0);
}
static void host_close(void *context) {
    HostContext *host = (HostContext *)context;
    host_void_call(context, host == NULL ? NULL : host->close_method, 1);
}

static HostContext *create_host_context(JNIEnv *env, jobject adapter) {
    HostContext *host = (HostContext *)calloc(1u, sizeof(HostContext));
    if (host == NULL) return NULL;
    if ((*env)->GetJavaVM(env, &host->vm) != JNI_OK) {
        free(host);
        return NULL;
    }
    jclass cls = (*env)->GetObjectClass(env, adapter);
    if (cls == NULL || (*env)->ExceptionCheck(env)) {
        if ((*env)->ExceptionCheck(env)) (*env)->ExceptionClear(env);
        if (cls != NULL) (*env)->DeleteLocalRef(env, cls);
        free(host);
        return NULL;
    }

    host->exchange_method =
        (*env)->GetMethodID(env, cls, "exchange", "(Ljava/lang/String;)Ljava/lang/String;");
    if ((*env)->ExceptionCheck(env) || host->exchange_method == NULL) {
        if ((*env)->ExceptionCheck(env)) (*env)->ExceptionClear(env);
        (*env)->DeleteLocalRef(env, cls);
        free(host);
        return NULL;
    }

    host->sign_method =
        (*env)->GetMethodID(env, cls, "sign", "(Ljava/lang/String;)Ljava/lang/String;");
    if ((*env)->ExceptionCheck(env) || host->sign_method == NULL) {
        if ((*env)->ExceptionCheck(env)) (*env)->ExceptionClear(env);
        host->sign_method = NULL;
    }

    host->registration_method = (*env)->GetMethodID(
        env, cls, "registrationEncode", "(Ljava/lang/String;)Ljava/lang/String;");
    if ((*env)->ExceptionCheck(env) || host->registration_method == NULL) {
        if ((*env)->ExceptionCheck(env)) (*env)->ExceptionClear(env);
        host->registration_method = NULL;
    }

    host->cancel_method = (*env)->GetMethodID(env, cls, "cancelAll", "()V");
    if ((*env)->ExceptionCheck(env) || host->cancel_method == NULL) {
        if ((*env)->ExceptionCheck(env)) (*env)->ExceptionClear(env);
        (*env)->DeleteLocalRef(env, cls);
        free(host);
        return NULL;
    }

    host->close_method = (*env)->GetMethodID(env, cls, "close", "()V");
    if ((*env)->ExceptionCheck(env) || host->close_method == NULL) {
        if ((*env)->ExceptionCheck(env)) (*env)->ExceptionClear(env);
        (*env)->DeleteLocalRef(env, cls);
        free(host);
        return NULL;
    }

    host->adapter = (*env)->NewGlobalRef(env, adapter);
    (*env)->DeleteLocalRef(env, cls);
    if (host->adapter == NULL || (*env)->ExceptionCheck(env)) {
        if ((*env)->ExceptionCheck(env)) (*env)->ExceptionClear(env);
        if (host->adapter != NULL) (*env)->DeleteGlobalRef(env, host->adapter);
        free(host);
        return NULL;
    }
    return host;
}

JNIEXPORT jstring JNICALL
Java_com_beixiaoguo_core_NativeBridge_nativeCreate(JNIEnv *env, jobject self,
                                                   jstring device_json,
                                                   jstring profile_json,
                                                   jobject host_adapter) {
    (void)self;
    char *device = copy_utf8(env, device_json);
    char *profile = copy_utf8(env, profile_json);
    if (device == NULL || profile == NULL) {
        free(device);
        free(profile);
        return (*env)->NewStringUTF(env, INPUT_ERROR);
    }

    char *response = NULL;
    if (host_adapter == NULL) {
        response = bxg_client_create_json((const uint8_t *)device, strlen(device),
                                          (const uint8_t *)profile, strlen(profile));
    } else {
        HostContext *host = create_host_context(env, host_adapter);
        if (host == NULL) {
            free(device);
            free(profile);
            return (*env)->NewStringUTF(env, INPUT_ERROR);
        }
        BxgHostCallbacks callbacks = {
            .abi_version = BXG_HOST_CALLBACKS_ABI_VERSION,
            .struct_size = sizeof(BxgHostCallbacks),
            .context = host,
            .exchange = host_exchange,
            .sign = host->sign_method != NULL ? host_sign : NULL,
            .registration_encode = host->registration_method != NULL ? host_registration : NULL,
            .cancel_all = host_cancel_all,
            .close = host_close
        };
        response = bxg_client_create_json_with_host(
            (const uint8_t *)device, strlen(device),
            (const uint8_t *)profile, strlen(profile), &callbacks);
    }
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
    char *arguments_utf8 = copy_utf8_with_limit(
        env, arguments_json, MAX_JNI_OPERATION_UTF16_UNITS, MAX_JNI_OPERATION_UTF8_BYTES);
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

JNIEXPORT jint JNICALL JNI_OnLoad(JavaVM *vm, void *reserved) {
    (void)vm;
    (void)reserved;
    return JNI_VERSION_1_6;
}
