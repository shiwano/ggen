#pragma once

#include <filesystem>
#include <optional>
#include <string>

namespace ggen::detail {

// The variable's value, unless it is unset or empty.
std::optional<std::string> env(const char* name);
std::string random_uuid();
std::optional<std::string> read_text(const std::filesystem::path& path);
// Writes `text` to a new file beside `path` and renames it into place.
void write_atomically(const std::filesystem::path& path, const std::string& text);

}  // namespace ggen::detail
