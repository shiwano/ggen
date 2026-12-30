#pragma once

#include <cstdint>

#define PLATFORM_WINDOWS 0
#define PLATFORM_LINUX 1
#define PLATFORM_MAC 0
#define WITH_EDITOR 1
#define TEXT(x) u##x
#define THIRD_PARTY_INCLUDES_START                                                                                     \
	_Pragma("GCC diagnostic push") _Pragma("GCC diagnostic ignored \"-Wshadow\"")                                      \
	    _Pragma("GCC diagnostic ignored \"-Wundef\"")
#define THIRD_PARTY_INCLUDES_END _Pragma("GCC diagnostic pop")

using int32 = std::int32_t;
using int64 = std::int64_t;
using uint8 = std::uint8_t;
using int16 = std::int16_t;
using uint16 = std::uint16_t;
using uint32 = std::uint32_t;
using TCHAR = char16_t;
using ANSICHAR = char;
