cmake_minimum_required(VERSION 3.14)
project(mtf-tool CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_subdirectory(libmtf)

add_executable(generate
    generate.cpp
)

target_link_libraries(generate PRIVATE mtf_writer)
