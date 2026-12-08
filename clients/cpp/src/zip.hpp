#pragma once

#include <cstdint>
#include <filesystem>
#include <istream>
#include <ostream>

namespace ggen::detail {

// Decodes `compressed` bytes of raw DEFLATE data from `in` to `out`. Throws `std::runtime_error`.
void inflate(std::istream& in, std::uint64_t compressed, std::ostream& out);

// Extracts the stored and deflated entries of a zip archive under `dest`, keeping the Unix mode of
// each file. Throws `std::runtime_error` for an entry outside `dest`, ZIP64 or a broken archive.
void extract(const std::filesystem::path& archive, const std::filesystem::path& dest);

}  // namespace ggen::detail
