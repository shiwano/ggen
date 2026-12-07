# frozen_string_literal: true

require "json"

root = File.expand_path("../../..", __dir__)
schemas = JSON.parse(File.read(File.join(root, "openapi.json")))["components"]["schemas"]
CLASSES = { "image" => "Image", "images" => "Images", "audio" => "Audio", "video" => "Video" }.freeze
JOB_OPTIONS = "?params: json_object?, ?components: json_object?, ?id: String?, ?on_log: log_block?"

def result_class(name, outputs)
  lookup = ->(output, type) { "(:#{output} | #{output.to_json}) -> #{type}" }
  fetches = outputs.map { |output, spec| lookup.call(output, CLASSES.fetch(spec["type"])) }
  lookups = outputs.map do |output, spec|
    lookup.call(output, CLASSES.fetch(spec["type"]) + (spec["required"] ? "" : "?"))
  end
  <<~RBS.lines.map { |line| line.strip.empty? ? line : "    #{line}" }.join
    class #{name} < Result
      def []: #{lookups.join("\n        | ")}
      def fetch: #{fetches.join("\n           | ")}
    end
  RBS
end

def overloads(kind, formats, result)
  arguments = "(#{kind.to_json} kind, inputs: json_object, #{formats}, #{JOB_OPTIONS}) ?{ (Progress) -> void }"
  { generate: "#{arguments} -> #{result}", submit: "#{arguments} -> Job[#{result}]" }
end

media = []
results = []
classes = []
signatures = []
methods = []
schemas.dig("JobRequest", "discriminator", "mapping").each do |kind, ref|
  next if kind == "fetch"

  schema_name = ref.split("/").last
  schema = schemas.fetch(schema_name)
  media << "    #{kind.to_json} => #{schema.fetch('x-media-inputs').to_json}.freeze,"
  name = schema_name.delete_suffix("Request")
  classes << "    class #{name} < Result; end"
  signatures << result_class(name, schema.fetch("x-outputs"))
  if (frames = schema["x-frame-outputs"])
    classes << "    class #{name}Frames < Result; end"
    signatures << result_class("#{name}Frames", frames)
    results << "    #{kind.to_json} => [Kinds::#{name}, Kinds::#{name}Frames].freeze,"
    methods << overloads(kind, '?formats: { ?video: "webm" }', "Kinds::#{name}")
    methods << overloads(kind, 'formats: { video: "png", ?audio: "wav" | "ogg" }', "Kinds::#{name}Frames")
  else
    results << "    #{kind.to_json} => [Kinds::#{name}, nil].freeze,"
    methods << overloads(kind, "?formats: json_object?", "Kinds::#{name}")
  end
end

File.write(File.join(__dir__, "../lib/ggen/kinds.rb"), <<~RUBY)
  # frozen_string_literal: true

  # Generated from openapi.json by scripts/generate.rb.
  class GGen
    # The input keys of each kind that hold files.
    MEDIA_INPUTS = {
  #{media.join("\n")}
    }.freeze

    # The result of each kind, by its outputs.
    module Kinds
  #{classes.join("\n")}
    end

    # The result class of each kind, and of its frames when `formats.video` is `png`.
    RESULTS = {
  #{results.join("\n")}
    }.freeze
  end
RUBY

signature = lambda do |method|
  lines = methods.map { |m| m.fetch(method.to_sym) }
  indent = " " * (method.length + 5)
  "  def #{method}: #{lines.join("\n#{indent}| ")}\n#{indent}| ..."
end

File.write(File.join(__dir__, "../sig/ggen/kinds.rbs"), <<~RBS)
  # Generated from openapi.json by scripts/generate.rb.
  class GGen
    # The result of each kind, by its outputs.
    module Kinds
  #{signatures.join("\n")}  end

    RESULTS: Hash[String, [singleton(Result), singleton(Result)?]]

  #{signature.call('generate')}

  #{signature.call('submit')}
  end
RBS
