#pragma once

#include <functional>
#include <stdexcept>
#include <stop_token>
#include <string>
#include <string_view>

namespace ggen::detail {

struct HttpError : std::runtime_error {
  using std::runtime_error::runtime_error;
};

struct Stopped : std::runtime_error {
  Stopped() : std::runtime_error("stopped") {}
};

// GETs `url` with the curl command, following redirects, and passes the body to `sink` as it
// arrives. Throws `HttpError` for a failure, with the message `HTTP <status>` for an error status,
// and `Stopped` once `stop` is requested.
void http_get(const std::string& url, const std::function<void(std::string_view)>& sink, std::stop_token stop);

}  // namespace ggen::detail
