#include <algorithm>
#include <exception>
#include <iostream>

#include "test.hpp"

namespace t {

std::vector<Case>& cases() {
  static std::vector<Case> all;
  return all;
}

}  // namespace t

void register_conformance_cases();
void register_binaries_cases();
void register_runpod_cases();
void register_sessions_cases();

// Usage: ggen_tests [--skip-tag <tag>]... [<substring of a name>]...
int main(int argc, char** argv) {
  register_conformance_cases();
  register_binaries_cases();
  register_runpod_cases();
  register_sessions_cases();
  std::vector<std::string> skipped_tags;
  std::vector<std::string> filters;
  for (int i = 1; i < argc; ++i) {
    std::string arg = argv[i];
    if (arg == "--skip-tag" && i + 1 < argc) {
      skipped_tags.emplace_back(argv[++i]);
    } else {
      filters.push_back(arg);
    }
  }
  int passed = 0;
  int failed = 0;
  int skipped = 0;
  for (const auto& c : t::cases()) {
    bool selected = filters.empty() || std::any_of(filters.begin(), filters.end(), [&](const std::string& f) {
                      return c.name.find(f) != std::string::npos;
                    });
    if (!selected) continue;
    if (std::any_of(c.tags.begin(), c.tags.end(), [&](const std::string& tag) {
          return std::find(skipped_tags.begin(), skipped_tags.end(), tag) != skipped_tags.end();
        })) {
      ++skipped;
      continue;
    }
    try {
      c.run();
      ++passed;
      std::cout << "ok      " << c.name << std::endl;
    } catch (const t::Skipped& e) {
      ++skipped;
      std::cout << "skip    " << c.name << " (" << e.what() << ")" << std::endl;
    } catch (const std::exception& e) {
      ++failed;
      std::cout << "FAILED  " << c.name << "\n        " << e.what() << std::endl;
    }
  }
  std::cout << passed << " passed, " << failed << " failed, " << skipped << " skipped" << std::endl;
  return failed == 0 ? 0 : 1;
}
