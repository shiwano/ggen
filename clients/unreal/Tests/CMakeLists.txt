# Compiles the plugin's sources and automation tests against Stubs/, the parts of the Unreal Engine API they use, and
# links the plugin's, so that a source of the C++ client without a wrapper in Private/Client fails the build.
cmake_minimum_required(VERSION 3.21)
project(ggen_unreal_compile LANGUAGES CXX)

set(PLUGIN ${CMAKE_CURRENT_SOURCE_DIR}/..)
set(CLIENT ${PLUGIN}/Source/ThirdParty/ggen)
set(TESTS ${CMAKE_CURRENT_SOURCE_DIR}/Host/Source/GGenTests)
if(NOT EXISTS ${CLIENT}/src)
  message(FATAL_ERROR "Source/ThirdParty/ggen is missing: run Scripts/vendor.py")
endif()

file(GLOB HEADERS CONFIGURE_DEPENDS
  ${PLUGIN}/Source/GGen/Public/*.h
  ${PLUGIN}/Source/GGen/Private/*.h
  ${TESTS}/Private/*.h
)
foreach(header IN LISTS HEADERS)
  get_filename_component(name ${header} NAME_WE)
  file(WRITE ${CMAKE_CURRENT_BINARY_DIR}/generated/${name}.generated.h "")
endforeach()

file(GLOB_RECURSE SOURCES CONFIGURE_DEPENDS ${PLUGIN}/Source/GGen/Private/*.cpp)
add_library(ggen_unreal OBJECT ${SOURCES})
target_compile_features(ggen_unreal PRIVATE cxx_std_20)
target_include_directories(ggen_unreal SYSTEM PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/Stubs)
target_include_directories(ggen_unreal PRIVATE
  ${CMAKE_CURRENT_BINARY_DIR}/generated
  ${PLUGIN}/Source/GGen/Public
  ${PLUGIN}/Source/GGen/Private
  ${CLIENT}
  ${CLIENT}/include
  ${CLIENT}/third_party
)

find_package(Threads REQUIRED)
add_executable(ggen_unreal_link Link.cpp)
target_compile_features(ggen_unreal_link PRIVATE cxx_std_20)
target_include_directories(ggen_unreal_link SYSTEM PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/Stubs)
target_link_libraries(ggen_unreal_link PRIVATE ggen_unreal Threads::Threads)

file(GLOB_RECURSE TEST_SOURCES CONFIGURE_DEPENDS ${TESTS}/Private/*.cpp)
add_library(ggen_unreal_tests OBJECT ${TEST_SOURCES})
target_compile_features(ggen_unreal_tests PRIVATE cxx_std_20)
target_include_directories(ggen_unreal_tests SYSTEM PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/Stubs)
target_include_directories(ggen_unreal_tests PRIVATE
  ${CMAKE_CURRENT_BINARY_DIR}/generated
  ${PLUGIN}/Source/GGen/Public
  ${TESTS}/Private
)

foreach(target ggen_unreal ggen_unreal_tests)
  target_compile_options(${target} PRIVATE -Wall -Wextra -Wshadow -Werror -Wno-unused-parameter)
endforeach()
