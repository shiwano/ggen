cmake_path(ABSOLUTE_PATH CMAKE_CURRENT_SOURCE_DIR OUTPUT_VARIABLE here NORMALIZE)
cmake_path(GET here PARENT_PATH client)
cmake_path(GET client PARENT_PATH clients)
cmake_path(GET clients PARENT_PATH root)

add_executable(echo_args echo_args.cpp)
target_compile_features(echo_args PRIVATE cxx_std_20)
target_include_directories(echo_args PRIVATE ${client}/third_party)
if(MSVC)
  target_compile_definitions(echo_args PRIVATE _CRT_SECURE_NO_WARNINGS)
endif()

set(readmes ${root}/README.md ${client}/README.md)
list(JOIN readmes "|" readme_list)
set(readme_examples ${CMAKE_CURRENT_BINARY_DIR}/readme_examples.cpp)
add_custom_command(
  OUTPUT ${readme_examples}
  COMMAND ${CMAKE_COMMAND} -DREADMES=${readme_list} -DOUTPUT=${readme_examples} -P ${CMAKE_CURRENT_SOURCE_DIR}/readme.cmake
  DEPENDS ${readmes} ${CMAKE_CURRENT_SOURCE_DIR}/readme.cmake
  VERBATIM
)

add_executable(ggen_tests
  main.cpp
  outputs.g.cpp
  support.cpp
  units_test.cpp
  binaries_test.cpp
  conformance_test.cpp
  runpod_test.cpp
  sessions_test.cpp
  ggen_test.cpp
  ${readme_examples}
)
target_link_libraries(ggen_tests PRIVATE ggen::ggen Threads::Threads)
target_include_directories(ggen_tests PRIVATE ${client}/src)
target_compile_definitions(ggen_tests PRIVATE GGEN_ROOT="${root}" ECHO_ARGS="$<TARGET_FILE:echo_args>")
add_dependencies(ggen_tests echo_args)
ggen_warnings(ggen_tests)

add_test(NAME ggen_tests COMMAND ggen_tests ${GGEN_TEST_ARGS})
