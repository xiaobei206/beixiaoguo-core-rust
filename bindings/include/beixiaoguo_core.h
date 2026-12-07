#ifndef BEIXIAOGUO_CORE_H
#define BEIXIAOGUO_CORE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

uint32_t bxg_abi_version(void);
char *bxg_client_create_json(const uint8_t *device_json, size_t device_json_len,
                             const uint8_t *profile_json, size_t profile_json_len);
char *bxg_client_call_json(uint64_t handle, const uint8_t *operation,
                           size_t operation_len, const uint8_t *arguments_json,
                           size_t arguments_json_len);
char *bxg_client_close(uint64_t handle, uint32_t grace_ms);
void bxg_free_string(char *value);

#ifdef __cplusplus
}
#endif

#endif
