cmake_minimum_required(VERSION 3.21)

file(STRINGS include/ggen/version.hpp GGEN_VERSION_LINE REGEX "constexpr const char\\* version = ")
string(REGEX MATCH "[0-9]+\\.[0-9]+\\.[0-9]+" GGEN_VERSION "${GGEN_VERSION_LINE}")
project(ggen VERSION ${GGEN_VERSION} LANGUAGES CXX)

option(GGEN_VENDORED_JSON "Use the nlohmann/json header in third_party/ instead of find_package(nlohmann_json)" ON)
option(GGEN_BUILD_TESTS "Build the tests" ${PROJECT_IS_TOP_LEVEL})
option(GGEN_WARNINGS_AS_ERRORS "Fail the build on a compiler warning" OFF)
option(GGEN_INSTALL "Install the library and its CMake package" ${PROJECT_IS_TOP_LEVEL})

include(GNUInstallDirs)
find_package(Threads REQUIRED)

add_library(ggen STATIC
  src/binary.cpp
  src/ggen.cpp
  src/http.cpp
  src/kinds.g.cpp
  src/process.cpp
  src/server.cpp
  src/session.cpp
  src/sha256.cpp
  src/util.cpp
  src/zip.cpp
)
if(WIN32)
  target_sources(ggen PRIVATE src/process_windows.cpp)
  target_compile_definitions(ggen PRIVATE UNICODE _UNICODE)
else()
  target_sources(ggen PRIVATE src/process_posix.cpp)
endif()
add_library(ggen::ggen ALIAS ggen)

target_compile_features(ggen PUBLIC cxx_std_20)
if(NOT MSVC)
  include(CheckCXXSourceCompiles)
  set(GGEN_STOP_TOKEN_SOURCE "#include <stop_token>
int main() { std::stop_source s; std::stop_callback c(s.get_token(), [] {}); return s.request_stop() ? 0 : 1; }")
  set(CMAKE_REQUIRED_FLAGS -std=c++20)
  check_cxx_source_compiles("${GGEN_STOP_TOKEN_SOURCE}" GGEN_STOP_TOKEN)
  if(NOT GGEN_STOP_TOKEN)
    set(CMAKE_REQUIRED_FLAGS "-std=c++20 -fexperimental-library")
    check_cxx_source_compiles("${GGEN_STOP_TOKEN_SOURCE}" GGEN_STOP_TOKEN_EXPERIMENTAL)
    if(NOT GGEN_STOP_TOKEN_EXPERIMENTAL)
      message(FATAL_ERROR "ggen needs std::stop_token, which this C++ standard library lacks")
    endif()
    target_compile_options(ggen PUBLIC -fexperimental-library)
    target_link_options(ggen PUBLIC -fexperimental-library)
  endif()
  unset(CMAKE_REQUIRED_FLAGS)
endif()
target_include_directories(ggen
  PUBLIC $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include> $<INSTALL_INTERFACE:${CMAKE_INSTALL_INCLUDEDIR}>
  PRIVATE src
)
target_link_libraries(ggen PRIVATE Threads::Threads)
if(GGEN_VENDORED_JSON)
  target_include_directories(ggen SYSTEM PUBLIC $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/third_party>)
else()
  find_package(nlohmann_json 3.11 REQUIRED)
  target_link_libraries(ggen PUBLIC nlohmann_json::nlohmann_json)
endif()

function(ggen_warnings target)
  if(MSVC)
    target_compile_options(${target} PRIVATE /W4 /utf-8 $<$<BOOL:${GGEN_WARNINGS_AS_ERRORS}>:/WX>)
    target_compile_definitions(${target} PRIVATE _CRT_SECURE_NO_WARNINGS)
  else()
    # GCC reports false maybe-uninitialized warnings inside nlohmann/json.
    target_compile_options(${target} PRIVATE -Wall -Wextra -Wpedantic -Wconversion -Wno-sign-conversion
                           $<$<CXX_COMPILER_ID:GNU>:-Wno-maybe-uninitialized>
                           $<$<BOOL:${GGEN_WARNINGS_AS_ERRORS}>:-Werror>)
  endif()
endfunction()
ggen_warnings(ggen)

set(GGEN_OPENAPI ${CMAKE_CURRENT_SOURCE_DIR}/../../openapi.json)
if(PROJECT_IS_TOP_LEVEL AND EXISTS ${GGEN_OPENAPI})
  add_executable(ggen_generate EXCLUDE_FROM_ALL scripts/generate.cpp)
  target_compile_features(ggen_generate PRIVATE cxx_std_20)
  target_include_directories(ggen_generate PRIVATE third_party)
  add_custom_target(generate
    COMMAND ggen_generate ${GGEN_OPENAPI} ${CMAKE_CURRENT_SOURCE_DIR}/src/kinds.g.cpp
    COMMENT "Generating src/kinds.g.cpp from openapi.json"
  )
endif()

find_program(GGEN_CLANG_FORMAT clang-format)
if(PROJECT_IS_TOP_LEVEL AND GGEN_CLANG_FORMAT)
  file(GLOB_RECURSE GGEN_FORMATTED CONFIGURE_DEPENDS
    ${CMAKE_CURRENT_SOURCE_DIR}/include/*.hpp ${CMAKE_CURRENT_SOURCE_DIR}/scripts/*.cpp
    ${CMAKE_CURRENT_SOURCE_DIR}/src/*.cpp ${CMAKE_CURRENT_SOURCE_DIR}/src/*.hpp
    ${CMAKE_CURRENT_SOURCE_DIR}/test/*.cpp ${CMAKE_CURRENT_SOURCE_DIR}/test/*.hpp)
  list(FILTER GGEN_FORMATTED EXCLUDE REGEX "\\.g\\.cpp$")
  add_custom_target(format COMMAND ${GGEN_CLANG_FORMAT} -i ${GGEN_FORMATTED})
  add_custom_target(format-check COMMAND ${GGEN_CLANG_FORMAT} --dry-run --Werror ${GGEN_FORMATTED})
endif()

if(GGEN_BUILD_TESTS)
  set(GGEN_TEST_ARGS "" CACHE STRING "Arguments of ggen_tests under ctest, such as --skip-tag;server")
  enable_testing()
  add_subdirectory(test)
endif()

if(GGEN_INSTALL)
  include(CMakePackageConfigHelpers)
  install(TARGETS ggen EXPORT ggenTargets)
  install(DIRECTORY include/ DESTINATION ${CMAKE_INSTALL_INCLUDEDIR})
  if(GGEN_VENDORED_JSON)
    install(DIRECTORY third_party/nlohmann DESTINATION ${CMAKE_INSTALL_INCLUDEDIR})
  endif()
  install(EXPORT ggenTargets NAMESPACE ggen:: DESTINATION ${CMAKE_INSTALL_LIBDIR}/cmake/ggen)
  configure_package_config_file(cmake/ggenConfig.cmake.in ${CMAKE_CURRENT_BINARY_DIR}/ggenConfig.cmake
    INSTALL_DESTINATION ${CMAKE_INSTALL_LIBDIR}/cmake/ggen)
  write_basic_package_version_file(${CMAKE_CURRENT_BINARY_DIR}/ggenConfigVersion.cmake
    COMPATIBILITY SameMinorVersion)
  install(FILES ${CMAKE_CURRENT_BINARY_DIR}/ggenConfig.cmake ${CMAKE_CURRENT_BINARY_DIR}/ggenConfigVersion.cmake
    DESTINATION ${CMAKE_INSTALL_LIBDIR}/cmake/ggen)
endif()
