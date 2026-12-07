# frozen_string_literal: true

require "fileutils"
require "zlib"

class GGen
  # @api private
  module Zip
    CHUNK = 1 << 16

    module_function

    def extract(archive, dest)
      File.open(archive, "rb") do |file|
        each_entry(file, archive) do |name, method, compressed, mode, local|
          parts = name.split("/")
          if name.include?("\\") || name.start_with?("/") || parts.any? { |p| p == ".." || p.include?(":") }
            raise "#{archive}: unsafe entry #{name}"
          end

          target = File.join(dest, *parts)
          if name.end_with?("/")
            FileUtils.mkdir_p(target)
            next
          end
          raise "#{archive}: #{name}: compression method #{method}" if compressed.positive? && ![0, 8].include?(method)

          FileUtils.mkdir_p(File.dirname(target))
          file.seek(local)
          header = read(file, 30, archive)
          data = local + 30 + u16(header, 26) + u16(header, 28)
          File.open(target, "wb") do |out|
            next unless compressed.positive?

            file.seek(data)
            method == 8 ? inflate(file, out, compressed) : IO.copy_stream(file, out, compressed)
          end
          File.chmod(mode, target) if mode != 0 && !Gem.win_platform?
        end
      end
    end

    def each_entry(file, archive)
      size = file.size
      tail_length = [size, 65_557].min
      raise "#{archive}: not a zip archive" if tail_length < 22

      file.seek(size - tail_length)
      tail = read(file, tail_length, archive)
      at_end = tail.rindex("PK\x05\x06".b, tail_length - 22)
      raise "#{archive}: not a zip archive" unless at_end

      count = u16(tail, at_end + 10)
      length = u32(tail, at_end + 12)
      offset = u32(tail, at_end + 16)
      raise "#{archive}: ZIP64 is not supported" if count == 0xffff || length == 0xffffffff || offset == 0xffffffff

      file.seek(offset)
      directory = read(file, length, archive)
      at = 0
      count.times do
        raise "#{archive}: broken central directory" if at + 46 > directory.bytesize || u32(directory, at) != 0x02014b50

        method = u16(directory, at + 10)
        compressed = u32(directory, at + 20)
        name_length = u16(directory, at + 28)
        skip = name_length + u16(directory, at + 30) + u16(directory, at + 32)
        mode = (u32(directory, at + 38) >> 16) & 0o777
        local = u32(directory, at + 42)
        raise "#{archive}: broken central directory" if at + 46 + name_length > directory.bytesize

        name = directory.byteslice(at + 46, name_length).to_s.force_encoding(Encoding::UTF_8)
        at += 46 + skip
        yield name, method, compressed, mode, local
      end
    end

    def u16(data, at)
      data.unpack1("v", offset: at) # : Integer
    end

    def u32(data, at)
      data.unpack1("V", offset: at) # : Integer
    end

    def read(file, length, archive)
      data = file.read(length)
      raise "#{archive}: truncated" if data.nil? || data.bytesize < length

      data
    end

    def inflate(file, out, compressed)
      inflater = Zlib::Inflate.new(-Zlib::MAX_WBITS)
      remaining = compressed
      while remaining.positive?
        chunk = file.read([remaining, CHUNK].min)
        break unless chunk

        remaining -= chunk.bytesize
        out.write(inflater.inflate(chunk))
      end
      out.write(inflater.finish)
    ensure
      inflater&.close
    end
  end
end
