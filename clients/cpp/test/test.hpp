#pragma once

#include <functional>
#include <sstream>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

namespace t {

// `server` cases run `target/debug/ggen`; `posix` cases run shell scripts.
struct Case {
  std::string name;
  std::vector<std::string> tags;
  std::function<void()> run;
};

std::vector<Case>& cases();

struct Register {
  Register(std::string name, std::vector<std::string> tags, std::function<void()> run) {
    cases().push_back({std::move(name), std::move(tags), std::move(run)});
  }
};

struct Failure : std::runtime_error {
  using std::runtime_error::runtime_error;
};

struct Skipped : std::runtime_error {
  using std::runtime_error::runtime_error;
};

template <typename T>
std::string show(const T& value) {
  if constexpr (requires(std::ostream& o) { o << value; }) {
    std::ostringstream out;
    out << value;
    return out.str();
  } else {
    return "(value)";
  }
}

[[noreturn]] inline void fail(const char* file, int line, const std::string& message) {
  throw Failure(std::string(file) + ":" + std::to_string(line) + ": " + message);
}

}  // namespace t

#define T_CAT2(a, b) a##b
#define T_CAT(a, b) T_CAT2(a, b)
#define TEST(name, ...)                                                                         \
  static void T_CAT(test_, __LINE__)();                                                         \
  static t::Register T_CAT(registered_, __LINE__)(name, {__VA_ARGS__}, T_CAT(test_, __LINE__)); \
  static void T_CAT(test_, __LINE__)()

#define CHECK(condition)                                                    \
  do {                                                                      \
    if (!(condition)) t::fail(__FILE__, __LINE__, "CHECK(" #condition ")"); \
  } while (0)

#define CHECK_EQ(actual, expected)                                                                                   \
  do {                                                                                                               \
    const auto t_actual = (actual);                                                                                  \
    const auto t_expected = (expected);                                                                              \
    if (!(t_actual == t_expected)) {                                                                                 \
      t::fail(__FILE__, __LINE__, #actual " == " #expected ": " + t::show(t_actual) + " != " + t::show(t_expected)); \
    }                                                                                                                \
  } while (0)

// Runs `statement`, which must throw `type`, and binds the exception to `name` for the checks after.
#define CHECK_THROWS(type, name, statement)                          \
  type name = [&]() -> type {                                        \
    try {                                                            \
      statement;                                                     \
    } catch (const type& e) {                                        \
      return e;                                                      \
    }                                                                \
    t::fail(__FILE__, __LINE__, #statement " did not throw " #type); \
  }()

#define SKIP(reason) throw t::Skipped(reason)
