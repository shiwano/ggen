// Prints its arguments and GGEN_TEST_ENV as JSON, then copies stdin to stderr.
#include <cstdlib>
#include <iostream>
#include <nlohmann/json.hpp>
#include <optional>
#include <string>
#include <vector>

#ifdef _WIN32
#define WIN32_LEAN_AND_MEAN
#include <windows.h>

static std::string narrow(const wchar_t* text) {
  int size = ::WideCharToMultiByte(CP_UTF8, 0, text, -1, nullptr, 0, nullptr, nullptr);
  std::string utf8(static_cast<std::size_t>(size > 0 ? size - 1 : 0), '\0');
  ::WideCharToMultiByte(CP_UTF8, 0, text, -1, utf8.data(), size, nullptr, nullptr);
  return utf8;
}

int wmain(int argc, wchar_t** argv) {
  std::vector<std::string> args;
  for (int i = 1; i < argc; ++i) args.push_back(narrow(argv[i]));
  const wchar_t* wide = _wgetenv(L"GGEN_TEST_ENV");
  std::optional<std::string> value = wide ? std::optional<std::string>(narrow(wide)) : std::nullopt;
#else
int main(int argc, char** argv) {
  std::vector<std::string> args(argv + 1, argv + argc);
  const char* raw = std::getenv("GGEN_TEST_ENV");
  std::optional<std::string> value = raw ? std::optional<std::string>(raw) : std::nullopt;
#endif
  nlohmann::json out{{"args", args}, {"env", value ? nlohmann::json(*value) : nlohmann::json(nullptr)}};
  std::cout << out.dump() << std::endl;
  std::cerr << std::cin.rdbuf();
  return !args.empty() && args[0] == "fail" ? 3 : 0;
}
