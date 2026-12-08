#ifndef BEIXIAOGUO_CORE_H
#define BEIXIAOGUO_CORE_H

#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#define BXG_HOST_CALLBACKS_ABI_VERSION 1

typedef int32_t (*BxgHostJsonCallback)(void *context,
                                      const uint8_t *input,
                                      size_t input_len,
                                      uint8_t *output,
                                      size_t output_capacity,
                                      size_t *output_len);
typedef void (*BxgHostVoidCallback)(void *context);

typedef struct {
    uint32_t abi_version;
    size_t struct_size;
    void *context;
    BxgHostJsonCallback exchange;
    BxgHostJsonCallback sign;
    BxgHostJsonCallback registration_encode;
    BxgHostVoidCallback cancel_all;
    BxgHostVoidCallback close;
} BxgHostCallbacks;

#ifdef __cplusplus
extern "C" {
#endif

uint32_t bxg_abi_version(void);
char *bxg_client_create_json(const uint8_t *device_json, size_t device_json_len,
                             const uint8_t *profile_json, size_t profile_json_len);
char *bxg_client_create_json_with_host(const uint8_t *device_json,
                                      size_t device_json_len,
                                      const uint8_t *profile_json,
                                      size_t profile_json_len,
                                      const BxgHostCallbacks *callbacks);
char *bxg_client_call_json(uint64_t handle, const uint8_t *operation,
                           size_t operation_len, const uint8_t *arguments_json,
                           size_t arguments_json_len);
char *bxg_client_close(uint64_t handle, uint32_t grace_ms);
void bxg_free_string(char *value);

#ifdef __cplusplus
}
#endif

#endif
