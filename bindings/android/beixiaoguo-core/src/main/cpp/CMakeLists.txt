cmake_minimum_required(VERSION 3.22.1)
project(beixiaoguo_core_jni C)

set(CORE_REPOSITORY_ROOT "${CMAKE_CURRENT_LIST_DIR}/../../../../../..")
set(CORE_LIBRARY "${CORE_REPOSITORY_ROOT}/build/native/android/${ANDROID_ABI}/libcore_ffi.so")
if(NOT EXISTS "${CORE_LIBRARY}")
    message(FATAL_ERROR "Missing Rust core library: ${CORE_LIBRARY}")
endif()

add_library(core_ffi SHARED IMPORTED)
set_target_properties(core_ffi PROPERTIES IMPORTED_LOCATION "${CORE_LIBRARY}")

add_library(bxg_jni SHARED jni_bridge.c)
target_include_directories(bxg_jni PRIVATE "${CORE_REPOSITORY_ROOT}/bindings/include")
target_link_libraries(bxg_jni core_ffi log)
