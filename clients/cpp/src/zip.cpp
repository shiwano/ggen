#include "zip.hpp"

#include <array>
#include <cstring>
#include <fstream>
#include <stdexcept>
#include <string>
#include <vector>

#include "process.hpp"

namespace ggen::detail {

namespace {

constexpr std::uint16_t LENGTH_BASE[29] = {3,  4,  5,  6,  7,  8,  9,  10, 11,  13,  15,  17,  19,  23, 27,
                                           31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258};
constexpr std::uint8_t LENGTH_EXTRA[29] = {0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2,
                                           2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0};
constexpr std::uint16_t DISTANCE_BASE[30] = {1,    2,    3,    4,    5,    7,    9,    13,    17,    25,
                                             33,   49,   65,   97,   129,  193,  257,  385,   513,   769,
                                             1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577};
constexpr std::uint8_t DISTANCE_EXTRA[30] = {0, 0, 0, 0, 1, 1, 2, 2,  3,  3,  4,  4,  5,  5,  6,
                                             6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13};
constexpr std::uint8_t CODE_LENGTH_ORDER[19] = {16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15};
constexpr std::size_t WINDOW = 32768;

// A table indexed by the next `bits` input bits, each entry the symbol << 4 | its code length.
struct Huffman {
  std::vector<std::uint32_t> table;
  int bits = 0;

  void build(const std::uint8_t* lengths, int count) {
    int counts[16] = {};
    bits = 0;
    for (int i = 0; i < count; ++i) {
      ++counts[lengths[i]];
      if (lengths[i] > bits) bits = lengths[i];
    }
    if (bits == 0) bits = 1;
    counts[0] = 0;
    int left = 1;
    for (int length = 1; length < 16; ++length) {
      left = (left << 1) - counts[length];
      if (left < 0) throw std::runtime_error("deflate: oversubscribed code");
    }
    int next[16] = {};
    for (int length = 1, code = 0; length < 16; ++length) {
      code = (code + counts[length - 1]) << 1;
      next[length] = code;
    }
    table.assign(std::size_t{1} << bits, 0);
    for (int symbol = 0; symbol < count; ++symbol) {
      int length = lengths[symbol];
      if (length == 0) continue;
      int code = next[length]++;
      std::uint32_t reversed = 0;
      for (int i = 0; i < length; ++i) reversed |= static_cast<std::uint32_t>((code >> i) & 1) << (length - 1 - i);
      auto entry = static_cast<std::uint32_t>(symbol) << 4 | static_cast<std::uint32_t>(length);
      for (std::size_t at = reversed; at < table.size(); at += std::size_t{1} << length) table[at] = entry;
    }
  }
};

class Inflater {
 public:
  Inflater(std::istream& in, std::uint64_t compressed, std::ostream& out) : in_(in), remaining_(compressed), out_(out) {
    input_.resize(65536);
    output_.reserve(WINDOW * 4);
  }

  void run() {
    bool last = false;
    while (!last) {
      last = take(1) != 0;
      switch (take(2)) {
        case 0:
          stored();
          break;
        case 1:
          fixed();
          break;
        case 2:
          dynamic();
          break;
        default:
          throw std::runtime_error("deflate: invalid block type");
      }
    }
    out_.write(reinterpret_cast<const char*>(output_.data()), static_cast<std::streamsize>(output_.size()));
    if (!out_) throw std::runtime_error("deflate: cannot write the output");
  }

 private:
  bool next_byte(std::uint8_t& byte) {
    if (at_ == filled_) {
      if (remaining_ == 0) return false;
      auto want = static_cast<std::size_t>(std::min<std::uint64_t>(remaining_, input_.size()));
      in_.read(reinterpret_cast<char*>(input_.data()), static_cast<std::streamsize>(want));
      filled_ = static_cast<std::size_t>(in_.gcount());
      at_ = 0;
      if (filled_ == 0) throw std::runtime_error("truncated");
      remaining_ -= filled_;
    }
    byte = input_[at_++];
    return true;
  }

  // Fills at least `n` bits, padding with zero bits past the end of the input.
  void fill(int n) {
    while (count_ < n) {
      std::uint8_t byte = 0;
      if (!next_byte(byte)) padding_ += 8;
      bits_ |= static_cast<std::uint64_t>(byte) << count_;
      count_ += 8;
    }
  }

  void drop(int n) {
    bits_ >>= n;
    count_ -= n;
    if (count_ < padding_) throw std::runtime_error("truncated");
  }

  std::uint32_t take(int n) {
    if (n == 0) return 0;
    fill(n);
    auto value = static_cast<std::uint32_t>(bits_ & ((std::uint64_t{1} << n) - 1));
    drop(n);
    return value;
  }

  int decode(const Huffman& code) {
    fill(code.bits);
    auto entry = code.table[bits_ & ((std::uint64_t{1} << code.bits) - 1)];
    int length = static_cast<int>(entry & 15);
    if (length == 0) throw std::runtime_error("deflate: invalid code");
    drop(length);
    return static_cast<int>(entry >> 4);
  }

  void emit(std::uint8_t byte) {
    output_.push_back(byte);
    if (output_.size() >= WINDOW * 3) flush();
  }

  // Writes all but the last window, which later matches may copy from.
  void flush() {
    auto keep = output_.size() - WINDOW;
    out_.write(reinterpret_cast<const char*>(output_.data()), static_cast<std::streamsize>(keep));
    if (!out_) throw std::runtime_error("deflate: cannot write the output");
    std::memmove(output_.data(), output_.data() + keep, WINDOW);
    output_.resize(WINDOW);
  }

  void stored() {
    drop(count_ % 8);
    auto length = take(16);
    auto complement = take(16);
    if ((length ^ 0xffff) != complement) throw std::runtime_error("deflate: invalid stored block");
    for (std::uint32_t i = 0; i < length; ++i) emit(static_cast<std::uint8_t>(take(8)));
  }

  void fixed() {
    if (fixed_lengths_.table.empty()) {
      std::uint8_t lengths[288];
      std::memset(lengths, 8, 144);
      std::memset(lengths + 144, 9, 112);
      std::memset(lengths + 256, 7, 24);
      std::memset(lengths + 280, 8, 8);
      fixed_lengths_.build(lengths, 288);
      std::uint8_t distances[30];
      std::memset(distances, 5, 30);
      fixed_distances_.build(distances, 30);
    }
    codes(fixed_lengths_, fixed_distances_);
  }

  void dynamic() {
    int literals = static_cast<int>(take(5)) + 257;
    int distances = static_cast<int>(take(5)) + 1;
    int code_lengths = static_cast<int>(take(4)) + 4;
    if (literals > 286 || distances > 30) throw std::runtime_error("deflate: invalid code counts");
    std::uint8_t order[19] = {};
    for (int i = 0; i < code_lengths; ++i) order[CODE_LENGTH_ORDER[i]] = static_cast<std::uint8_t>(take(3));
    Huffman lengths_code;
    lengths_code.build(order, 19);
    std::uint8_t lengths[286 + 30] = {};
    int total = literals + distances;
    for (int i = 0; i < total;) {
      int symbol = decode(lengths_code);
      if (symbol < 16) {
        lengths[i++] = static_cast<std::uint8_t>(symbol);
        continue;
      }
      int repeat = 0;
      std::uint8_t value = 0;
      if (symbol == 16) {
        if (i == 0) throw std::runtime_error("deflate: repeat without a length");
        value = lengths[i - 1];
        repeat = 3 + static_cast<int>(take(2));
      } else if (symbol == 17) {
        repeat = 3 + static_cast<int>(take(3));
      } else {
        repeat = 11 + static_cast<int>(take(7));
      }
      if (i + repeat > total) throw std::runtime_error("deflate: too many lengths");
      while (repeat-- > 0) lengths[i++] = value;
    }
    if (lengths[256] == 0) throw std::runtime_error("deflate: no end-of-block code");
    Huffman literal_code;
    Huffman distance_code;
    literal_code.build(lengths, literals);
    distance_code.build(lengths + literals, distances);
    codes(literal_code, distance_code);
  }

  void codes(const Huffman& literal_code, const Huffman& distance_code) {
    for (;;) {
      int symbol = decode(literal_code);
      if (symbol < 256) {
        emit(static_cast<std::uint8_t>(symbol));
        continue;
      }
      if (symbol == 256) return;
      symbol -= 257;
      if (symbol >= 29) throw std::runtime_error("deflate: invalid length code");
      std::size_t length = LENGTH_BASE[symbol] + take(LENGTH_EXTRA[symbol]);
      int distance_symbol = decode(distance_code);
      if (distance_symbol >= 30) throw std::runtime_error("deflate: invalid distance code");
      std::size_t distance = DISTANCE_BASE[distance_symbol] + take(DISTANCE_EXTRA[distance_symbol]);
      if (distance > output_.size()) throw std::runtime_error("deflate: distance before the start");
      for (std::size_t i = 0; i < length; ++i) emit(output_[output_.size() - distance]);
    }
  }

  std::istream& in_;
  std::uint64_t remaining_;
  std::ostream& out_;
  std::vector<std::uint8_t> input_;
  std::size_t at_ = 0;
  std::size_t filled_ = 0;
  std::uint64_t bits_ = 0;
  int count_ = 0;
  int padding_ = 0;
  std::vector<std::uint8_t> output_;
  Huffman fixed_lengths_;
  Huffman fixed_distances_;
};

std::uint16_t u16(const std::uint8_t* p) { return static_cast<std::uint16_t>(p[0] | p[1] << 8); }

std::uint32_t u32(const std::uint8_t* p) {
  return static_cast<std::uint32_t>(p[0]) | static_cast<std::uint32_t>(p[1]) << 8 |
         static_cast<std::uint32_t>(p[2]) << 16 | static_cast<std::uint32_t>(p[3]) << 24;
}

std::vector<std::uint8_t> read_at(std::ifstream& file, std::uint64_t offset, std::size_t length) {
  std::vector<std::uint8_t> data(length);
  file.clear();
  file.seekg(static_cast<std::streamoff>(offset));
  file.read(reinterpret_cast<char*>(data.data()), static_cast<std::streamsize>(length));
  if (static_cast<std::size_t>(file.gcount()) != length) throw std::runtime_error("truncated");
  return data;
}

}  // namespace

void inflate(std::istream& in, std::uint64_t compressed, std::ostream& out) { Inflater(in, compressed, out).run(); }

void extract(const std::filesystem::path& archive, const std::filesystem::path& dest) {
  auto where = to_utf8(archive) + ": ";
  std::ifstream file(archive, std::ios::binary);
  if (!file) throw std::runtime_error(where + "cannot open");
  file.seekg(0, std::ios::end);
  auto size = static_cast<std::uint64_t>(file.tellg());
  auto tail_length = static_cast<std::size_t>(std::min<std::uint64_t>(size, 65557));
  if (tail_length < 22) throw std::runtime_error(where + "not a zip archive");
  std::vector<std::uint8_t> tail;
  try {
    tail = read_at(file, size - tail_length, tail_length);
  } catch (const std::runtime_error& e) {
    throw std::runtime_error(where + e.what());
  }
  std::size_t end = std::string::npos;
  for (std::size_t at = tail_length - 22 + 1; at-- > 0;) {
    if (u32(&tail[at]) == 0x06054b50) {
      end = at;
      break;
    }
  }
  if (end == std::string::npos) throw std::runtime_error(where + "not a zip archive");
  auto count = u16(&tail[end + 10]);
  auto length = u32(&tail[end + 12]);
  auto offset = u32(&tail[end + 16]);
  if (count == 0xffff || length == 0xffffffff || offset == 0xffffffff) {
    throw std::runtime_error(where + "ZIP64 is not supported");
  }
  std::vector<std::uint8_t> directory;
  try {
    directory = read_at(file, offset, length);
  } catch (const std::runtime_error& e) {
    throw std::runtime_error(where + e.what());
  }
  std::size_t at = 0;
  for (int i = 0; i < count; ++i) {
    if (at + 46 > directory.size() || u32(&directory[at]) != 0x02014b50) {
      throw std::runtime_error(where + "broken central directory");
    }
    auto method = u16(&directory[at + 10]);
    auto compressed = u32(&directory[at + 20]);
    auto name_length = u16(&directory[at + 28]);
    auto skip = std::size_t{name_length} + u16(&directory[at + 30]) + u16(&directory[at + 32]);
    auto mode = (u32(&directory[at + 38]) >> 16) & 0777;
    auto local = u32(&directory[at + 42]);
    if (at + 46 + name_length > directory.size()) throw std::runtime_error(where + "broken central directory");
    std::string name(reinterpret_cast<const char*>(&directory[at + 46]), name_length);
    at += 46 + skip;

    std::vector<std::string> parts;
    for (std::size_t start = 0;;) {
      auto slash = name.find('/', start);
      parts.push_back(name.substr(start, slash - start));
      if (slash == std::string::npos) break;
      start = slash + 1;
    }
    bool unsafe = name.find('\\') != std::string::npos || name.starts_with('/');
    for (const auto& part : parts) unsafe = unsafe || part == ".." || part.find(':') != std::string::npos;
    if (unsafe) throw std::runtime_error(where + "unsafe entry " + name);
    auto target = dest;
    for (const auto& part : parts) {
      if (!part.empty()) target /= from_utf8(part);
    }
    if (name.ends_with('/')) {
      std::filesystem::create_directories(target);
      continue;
    }
    if (compressed > 0 && method != 0 && method != 8) {
      throw std::runtime_error(where + name + ": compression method " + std::to_string(method));
    }
    std::filesystem::create_directories(target.parent_path());
    try {
      auto header = read_at(file, local, 30);
      std::uint64_t data = std::uint64_t{local} + 30 + u16(&header[26]) + u16(&header[28]);
      std::ofstream out(target, std::ios::binary | std::ios::trunc);
      if (!out) throw std::runtime_error("cannot write " + to_utf8(target));
      if (compressed > 0) {
        file.clear();
        file.seekg(static_cast<std::streamoff>(data));
        if (method == 8) {
          inflate(file, compressed, out);
        } else {
          std::vector<char> buffer(65536);
          for (std::uint64_t left = compressed; left > 0;) {
            auto n = static_cast<std::size_t>(std::min<std::uint64_t>(left, buffer.size()));
            file.read(buffer.data(), static_cast<std::streamsize>(n));
            if (static_cast<std::size_t>(file.gcount()) != n) throw std::runtime_error("truncated");
            out.write(buffer.data(), static_cast<std::streamsize>(n));
            left -= n;
          }
        }
      }
      out.close();
      if (!out) throw std::runtime_error("cannot write " + to_utf8(target));
    } catch (const std::runtime_error& e) {
      throw std::runtime_error(where + e.what());
    }
    if (mode != 0 && !is_windows()) {
      std::filesystem::permissions(target, static_cast<std::filesystem::perms>(mode),
                                   std::filesystem::perm_options::replace);
    }
  }
}

}  // namespace ggen::detail
