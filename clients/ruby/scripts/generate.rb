# frozen_string_literal: true

require "json"

root = File.expand_path("../../..", __dir__)
schemas = JSON.parse(File.read(File.join(root, "openapi.json")))["components"]["schemas"]
CLASSES = { "image" => "Image", "images" => "Images", "audio" => "Audio", "video" => "Video",
            "transcript" => "Transcript", "beats" => "Beats", "raster" => "Raster", "intrinsics" => "Intrinsics",
            "embedding" => "Embedding", "detections" => "Detections", "shots" => "Shots", "tracks" => "Tracks",
            "poses" => "Poses", "faces" => "Faces", "caption" => "Caption", "classes" => "Classes",
            "trajectories" => "Trajectories", "cameras" => "Cameras" }.freeze
JOB_OPTIONS = "?id: String?, ?on_log: log_block?"
STRING_KEYS = "Hash[String, json]"
REFS = {
  "MediaRef" => "media", "GuideMedia" => "guide_media", "VideoInput" => "video_input",
  "Take" => "take", "VoiceReference" => "voice_reference",
  "Component" => "component", "ComponentWithLoras" => "component_with_loras",
  "Point" => "point", "Box" => "box"
}.freeze

def literal(value) = value.is_a?(String) ? value.to_json : value.to_s

def ref_name(ref) = ref.split("/").last

def field_type(path, schema)
  return schema["enum"].map { |value| literal(value) }.join(" | ") if schema["enum"]
  return REFS.fetch(ref_name(schema["$ref"])) { raise "#{path}: unsupported #{schema['$ref']}" } if schema["$ref"]

  case schema["type"]
  when "integer" then "Integer"
  when "number" then "(Integer | Float)"
  when "string" then "String"
  when "boolean" then "bool"
  when "array" then "Array[#{field_type(path, schema.fetch('items'))}]"
  else raise "#{path}: unsupported schema #{schema.to_json}"
  end
end

def record(path, schema, optional: false)
  required = schema.fetch("required", [])
  fields = schema.fetch("properties", {}).sort.map do |key, property|
    raise "#{path}: #{key} cannot be a record key" unless key.match?(/\A[a-z_][A-Za-z0-9_]*\z/)

    mark = !optional && required.include?(key) ? "" : "?"
    "#{mark}#{key}: #{field_type("#{path}.#{key}", property)}"
  end
  fields.empty? ? "{ }" : "{ #{fields.join(', ')} }"
end

def result_class(name, outputs)
  lookup = ->(output, type) { "(:#{output} | #{output.to_json}) -> #{type}" }
  fetches = outputs.map { |output, spec| lookup.call(output, CLASSES.fetch(spec["type"])) }
  lookups = outputs.map do |output, spec|
    lookup.call(output, CLASSES.fetch(spec["type"]) + (spec["required"] ? "" : "?"))
  end
  keys = outputs.map do |output, spec|
    "#{'?' unless spec['required']}#{output}: #{CLASSES.fetch(spec['type'])}"
  end
  <<~RBS.lines.map { |line| line.strip.empty? ? line : "    #{line}" }.join
    class #{name} < Result
      def []: #{lookups.join("\n        | ")}
      def fetch: #{fetches.join("\n           | ")}
      def deconstruct_keys: (Array[Symbol]? keys) -> { #{keys.join(', ')} }
    end
  RBS
end

def kind_type(kind) = "#{kind.to_json} | :#{kind.to_json}"

def typed(alias_name, part) = "(Kinds::#{alias_name}_#{part} | #{STRING_KEYS})"

def overloads(kind, alias_name, formats, result)
  arguments = "(#{kind_type(kind)} kind, inputs: #{typed(alias_name, 'inputs')}, #{formats}, " \
              "?params: #{typed(alias_name, 'params')}?, ?components: #{typed(alias_name, 'components')}?, " \
              "#{JOB_OPTIONS}) ?{ (Progress) -> void }"
  { run: "#{arguments} -> #{result}", submit: "#{arguments} -> Job[#{result}]" }
end

def fetch_overloads(kind, alias_name)
  components = alias_name && "?components: #{typed(alias_name, 'components')}?, "
  arguments = "(#{kind} kind, #{components}?verify: bool, #{JOB_OPTIONS}) ?{ (Progress) -> void }"
  { fetch: "#{arguments} -> nil", submit_fetch: "#{arguments} -> Job[nil]" }
end

media = []
results = []
classes = []
signatures = []
aliases = []
kinds = []
methods = []
fetches = []
schemas.dig("JobRequest", "discriminator", "mapping").each do |kind, ref|
  next if kind == "fetch"

  schema_name = ref_name(ref)
  schema = schemas.fetch(schema_name)
  props = schema.fetch("properties")
  media << "    #{kind.to_json} => #{schema.fetch('x-media-inputs').to_json}.freeze,"
  name = schema_name.delete_suffix("Request")
  alias_name = kind.gsub(/[^a-z0-9]+/, "_")
  variants = schema.fetch("x-format-outputs", []).to_h { |variant| [variant.fetch("name"), variant] }
  formats = props.fetch("formats")
  formats_type = if formats["oneOf"]
                   formats["oneOf"].map { |variant| record("#{kind}: formats", variant) }.join(" | ")
                 else
                   record("#{kind}: formats", formats, optional: true)
                 end
  aliases << "    type #{alias_name}_inputs = #{record("#{kind}: inputs", props.fetch('inputs'))}"
  aliases << "    type #{alias_name}_params = #{record("#{kind}: params", props.fetch('params'), optional: true)}"
  aliases << "    type #{alias_name}_formats = #{formats_type}"
  aliases << "    type #{alias_name}_components = " \
             "#{record("#{kind}: components", props.fetch('components'), optional: true)}"
  kinds << kind_type(kind)
  fetches << fetch_overloads(kind_type(kind), alias_name)

  classes << "    class #{name} < Result; end"
  signatures << result_class(name, schema.fetch("x-outputs"))
  variants.each_value do |variant|
    classes << "    class #{name}#{variant['name']} < Result; end"
    signatures << result_class("#{name}#{variant['name']}", variant.fetch("outputs"))
  end
  table = { "default" => name }.merge(variants.keys.to_h { |variant| [variant.downcase, "#{name}#{variant}"] })
  results << "    #{kind.to_json} => { #{table.map { |key, value| "#{key}: Kinds::#{value}" }.join(', ')} }.freeze,"
  if variants.empty?
    methods << overloads(kind, alias_name, "?formats: #{typed(alias_name, 'formats')}?", "Kinds::#{name}")
    next
  end

  by_key = formats["oneOf"].to_h { |variant| [variant.fetch("properties").keys.sort.join(","), variant] }
  variant_formats = lambda do |keys|
    record("#{kind}: formats", by_key.fetch(keys))
  end
  union = ->(*names) { "(#{names.map { |n| "Kinds::#{n}" }.join(' | ')})" }
  video = by_key.fetch("frames,video")
  beside = record("#{kind}: formats", video.merge("required" => ["frames"]))
  alone = record("#{kind}: formats", video.merge("properties" => video.fetch("properties").except("frames")))
  methods << overloads(kind, alias_name, "?formats: #{alone}", "Kinds::#{name}")
  methods << overloads(kind, alias_name, "formats: #{beside}", "Kinds::#{name}VideoFrames")
  if variants["Frames"]
    methods << overloads(kind, alias_name, "formats: #{variant_formats.call('images')}", "Kinds::#{name}Frames")
  end
  if variants["Frame"]
    methods << overloads(kind, alias_name, "formats: #{variant_formats.call('frame,image')}", "Kinds::#{name}Frame")
  end
  if variants["Audio"]
    methods << overloads(kind, alias_name, "formats: #{variant_formats.call('audio')}", "Kinds::#{name}Audio")
  end
  if variants["Raster"]
    methods << overloads(kind, alias_name, "formats: #{variant_formats.call('raster')}", "Kinds::#{name}Raster")
  end
  methods << overloads(kind, alias_name, "?formats: #{typed(alias_name, 'formats')}?", union.call(*table.values))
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

    # The result class of each kind under the default formats, and of a video under `frames`, `images`,
    # `image`, `audio`, and `raster`.
    RESULTS = {
  #{results.join("\n")}
    }.freeze
  end
RUBY

signature = lambda do |method, lines|
  indent = " " * (method.length + 5)
  "  def #{method}: #{lines.map { |m| m.fetch(method.to_sym) }.join("\n#{indent}| ")}"
end

File.write(File.join(__dir__, "../sig/ggen/kinds.rbs"), <<~RBS)
  # Generated from openapi.json by scripts/generate.rb.
  class GGen
    # The result of each kind, by its outputs, and the request of each kind: `<kind>_inputs`,
    # `<kind>_params`, `<kind>_formats` and `<kind>_components`, with each run of other characters
    # in the kind replaced by `_`.
    module Kinds
      type media = String | _ToPath | { path: String } | { upload: String }
      type guide_media = { frame: Integer, path: String } | { frame: Integer, upload: String }
      type video_input = media | { frames: Array[media], fps: Integer | Float, ?audio: media }
      type take = { text: String, audio: media }
      type voice_reference = { audio: media, ?text: String }
      type lora = { file: String, ?sha256: String, ?strength: Integer | Float, ?url: String }
      type component = { } | { file: String, ?sha256: String, ?url: String }
      type component_with_loras = { ?loras: Array[lora] } | { file: String, ?loras: Array[lora], ?sha256: String, ?url: String }
      type point = { x: Integer, y: Integer, ?foreground: bool }
      type box = { x0: Integer, y0: Integer, x1: Integer, y1: Integer }

  #{aliases.join("\n")}

      type kind = #{kinds.join("\n              | ")}

  #{signatures.join("\n")}  end

    RESULTS: Hash[String, Hash[Symbol, singleton(Result)]]

  #{signature.call('run', methods)}

  #{signature.call('submit', methods)}

  #{signature.call('fetch', fetches + [fetch_overloads('Kinds::kind', nil)])}

  #{signature.call('submit_fetch', fetches + [fetch_overloads('Kinds::kind', nil)])}
  end
RBS
