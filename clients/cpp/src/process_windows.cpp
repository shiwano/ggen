#ifndef NOMINMAX
#define NOMINMAX
#endif
#ifndef WIN32_LEAN_AND_MEAN
#define WIN32_LEAN_AND_MEAN
#endif
#include <windows.h>

#include <algorithm>
#include <cwchar>
#include <cwctype>
#include <mutex>
#include <system_error>

#include "process.hpp"

namespace ggen::detail {

namespace {

std::wstring widen(std::string_view text) {
  if (text.empty()) return {};
  int size = ::MultiByteToWideChar(CP_UTF8, 0, text.data(), static_cast<int>(text.size()), nullptr, 0);
  std::wstring wide(static_cast<std::size_t>(size), L'\0');
  ::MultiByteToWideChar(CP_UTF8, 0, text.data(), static_cast<int>(text.size()), wide.data(), size);
  return wide;
}

std::string narrow(std::wstring_view text) {
  if (text.empty()) return {};
  int size =
      ::WideCharToMultiByte(CP_UTF8, 0, text.data(), static_cast<int>(text.size()), nullptr, 0, nullptr, nullptr);
  std::string utf8(static_cast<std::size_t>(size), '\0');
  ::WideCharToMultiByte(CP_UTF8, 0, text.data(), static_cast<int>(text.size()), utf8.data(), size, nullptr, nullptr);
  return utf8;
}

// Quotes an argument the way `CommandLineToArgvW` and the C runtime split it.
void append_argument(std::wstring& line, const std::wstring& argument) {
  if (!line.empty()) line += L' ';
  if (!argument.empty() && argument.find_first_of(L" \t\n\v\"") == std::wstring::npos) {
    line += argument;
    return;
  }
  line += L'"';
  std::size_t backslashes = 0;
  for (wchar_t c : argument) {
    if (c == L'\\') {
      ++backslashes;
      continue;
    }
    if (c == L'"') {
      line.append(backslashes * 2 + 1, L'\\');
    } else {
      line.append(backslashes, L'\\');
    }
    backslashes = 0;
    line += c;
  }
  line.append(backslashes * 2, L'\\');
  line += L'"';
}

bool same_name(std::wstring_view a, std::wstring_view b) {
  if (a.size() != b.size()) return false;
  for (std::size_t i = 0; i < a.size(); ++i) {
    if (std::towupper(a[i]) != std::towupper(b[i])) return false;
  }
  return true;
}

std::wstring environment_block(const Env& env) {
  std::vector<std::wstring> overrides{L"GGEN_API_KEY"};
  for (const auto& [key, value] : env) overrides.push_back(widen(key));
  std::wstring block;
  wchar_t* strings = ::GetEnvironmentStringsW();
  for (const wchar_t* e = strings; e && *e; e += std::wcslen(e) + 1) {
    std::wstring_view entry(e);
    // Entries such as `=C:=C:\dir` keep their leading `=`.
    auto name = entry.substr(0, entry.find(L'=', 1));
    bool replaced = false;
    for (const auto& o : overrides) replaced = replaced || same_name(o, name);
    if (!replaced) {
      block.append(entry);
      block.push_back(L'\0');
    }
  }
  if (strings) ::FreeEnvironmentStringsW(strings);
  for (const auto& [key, value] : env) {
    block += widen(key) + L"=" + widen(value);
    block.push_back(L'\0');
  }
  block.push_back(L'\0');
  return block;
}

void close_handle(HANDLE& handle) {
  if (handle != nullptr && handle != INVALID_HANDLE_VALUE) {
    ::CloseHandle(handle);
  }
  handle = nullptr;
}

std::system_error last_error(const std::string& what) {
  return std::system_error(static_cast<int>(::GetLastError()), std::system_category(), what);
}

// Makes a pipe whose child end alone is inheritable.
void make_pipe(HANDLE& parent, HANDLE& child, bool child_reads) {
  SECURITY_ATTRIBUTES attributes{sizeof(SECURITY_ATTRIBUTES), nullptr, TRUE};
  HANDLE read_end = nullptr;
  HANDLE write_end = nullptr;
  if (!::CreatePipe(&read_end, &write_end, &attributes, 0)) throw last_error("CreatePipe");
  parent = child_reads ? write_end : read_end;
  child = child_reads ? read_end : write_end;
  ::SetHandleInformation(parent, HANDLE_FLAG_INHERIT, 0);
}

std::size_t read_handle(HANDLE handle, char* buffer, std::size_t size) {
  DWORD n = 0;
  if (!::ReadFile(handle, buffer, static_cast<DWORD>(size), &n, nullptr)) return 0;
  return n;
}

}  // namespace

std::string ExitStatus::describe() const { return " with " + std::to_string(code); }

struct Child::Impl {
  HANDLE process = nullptr;
  DWORD pid = 0;
  HANDLE in = nullptr;
  HANDLE out = nullptr;
  HANDLE err = nullptr;
  std::mutex lock;
  bool waited = false;
  ExitStatus status;

  ~Impl() {
    close_handle(in);
    close_handle(out);
    close_handle(err);
    close_handle(process);
  }
};

Child::Child(std::unique_ptr<Impl> impl) : impl_(std::move(impl)) {}

Child::~Child() = default;

std::unique_ptr<Child> Child::spawn(const std::filesystem::path& program, const std::vector<std::string>& args,
                                    const Env& env, bool pipe_stdin, bool search) {
  std::wstring line;
  append_argument(line, program.wstring());
  for (const auto& a : args) append_argument(line, widen(a));
  std::wstring block = environment_block(env);

  auto impl = std::make_unique<Impl>();
  HANDLE child_in = nullptr;
  HANDLE child_out = nullptr;
  HANDLE child_err = nullptr;
  auto close_children = [&] {
    close_handle(child_in);
    close_handle(child_out);
    close_handle(child_err);
  };
  try {
    if (pipe_stdin) {
      make_pipe(impl->in, child_in, true);
    } else {
      SECURITY_ATTRIBUTES attributes{sizeof(SECURITY_ATTRIBUTES), nullptr, TRUE};
      child_in = ::CreateFileW(L"NUL", GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, &attributes, OPEN_EXISTING, 0,
                               nullptr);
      if (child_in == INVALID_HANDLE_VALUE) throw last_error("NUL");
    }
    make_pipe(impl->out, child_out, false);
    make_pipe(impl->err, child_err, false);
  } catch (...) {
    close_children();
    throw;
  }

  // Only the three child ends are inherited, also while another thread spawns a child.
  HANDLE inherited[3] = {child_in, child_out, child_err};
  SIZE_T size = 0;
  ::InitializeProcThreadAttributeList(nullptr, 1, 0, &size);
  std::vector<char> storage(size);
  auto* list = reinterpret_cast<LPPROC_THREAD_ATTRIBUTE_LIST>(storage.data());
  if (!::InitializeProcThreadAttributeList(list, 1, 0, &size) ||
      !::UpdateProcThreadAttribute(list, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, inherited, sizeof(inherited), nullptr,
                                   nullptr)) {
    auto error = last_error("UpdateProcThreadAttribute");
    close_children();
    throw error;
  }

  STARTUPINFOEXW startup{};
  startup.StartupInfo.cb = sizeof(startup);
  startup.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
  startup.StartupInfo.hStdInput = child_in;
  startup.StartupInfo.hStdOutput = child_out;
  startup.StartupInfo.hStdError = child_err;
  startup.lpAttributeList = list;
  PROCESS_INFORMATION info{};
  std::wstring application = program.wstring();
  BOOL created = ::CreateProcessW(search ? nullptr : application.c_str(), line.data(), nullptr, nullptr, TRUE,
                                  CREATE_NO_WINDOW | CREATE_UNICODE_ENVIRONMENT | EXTENDED_STARTUPINFO_PRESENT,
                                  block.data(), nullptr, &startup.StartupInfo, &info);
  auto error = created ? std::system_error(0, std::system_category()) : last_error(narrow(application));
  ::DeleteProcThreadAttributeList(list);
  close_children();
  if (!created) throw error;
  ::CloseHandle(info.hThread);
  impl->process = info.hProcess;
  impl->pid = info.dwProcessId;
  return std::unique_ptr<Child>(new Child(std::move(impl)));
}

std::int64_t Child::pid() const { return impl_->pid; }

std::size_t Child::read_stdout(char* buffer, std::size_t size) { return read_handle(impl_->out, buffer, size); }

std::size_t Child::read_stderr(char* buffer, std::size_t size) { return read_handle(impl_->err, buffer, size); }

bool Child::write_stdin(std::string_view data) {
  if (impl_->in == nullptr) return false;
  while (!data.empty()) {
    DWORD n = 0;
    auto chunk = static_cast<DWORD>(std::min<std::size_t>(data.size(), 1u << 20));
    if (!::WriteFile(impl_->in, data.data(), chunk, &n, nullptr)) return false;
    data.remove_prefix(n);
  }
  return true;
}

void Child::close_stdin() { close_handle(impl_->in); }

void Child::close_output() {
  close_handle(impl_->out);
  close_handle(impl_->err);
}

void Child::kill() { ::TerminateProcess(impl_->process, 1); }

ExitStatus Child::wait() {
  ::WaitForSingleObject(impl_->process, INFINITE);
  std::lock_guard guard(impl_->lock);
  if (!impl_->waited) {
    DWORD code = 0;
    ::GetExitCodeProcess(impl_->process, &code);
    impl_->status.code = static_cast<int>(code);
    impl_->waited = true;
  }
  return impl_->status;
}

std::string to_utf8(const std::filesystem::path& path) { return narrow(path.native()); }

std::filesystem::path from_utf8(std::string_view text) { return std::filesystem::path(widen(text)); }

bool is_windows() { return true; }

std::optional<std::pair<std::uint64_t, std::uint64_t>> file_identity(const std::filesystem::path& path) {
  HANDLE file = ::CreateFileW(path.c_str(), 0, FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE, nullptr,
                              OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS, nullptr);
  if (file == INVALID_HANDLE_VALUE) return std::nullopt;
  BY_HANDLE_FILE_INFORMATION info{};
  BOOL read = ::GetFileInformationByHandle(file, &info);
  ::CloseHandle(file);
  if (!read) return std::nullopt;
  return std::pair{static_cast<std::uint64_t>(info.dwVolumeSerialNumber),
                   static_cast<std::uint64_t>(info.nFileIndexHigh) << 32 | info.nFileIndexLow};
}

}  // namespace ggen::detail
