# frozen_string_literal: true

require "json"

root = File.expand_path("../../..", __dir__)
schemas = JSON.parse(File.read(File.join(root, "openapi.json")))["components"]["schemas"]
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

SESSION_OUTPUTS = schemas.dig("SessionOutput", "discriminator", "mapping")
                         .transform_values { |ref| ref_name(ref) }.freeze
CLASSES = SESSION_OUTPUTS.transform_values { |name| name[/\ASession(.*)Output\z/, 1] }.freeze
FILE_KEYS = %w[name type mediaType size sha256 file].freeze
# The nested classes whose name is not their schema's, or that have no schema.
NESTED_NAMES = { "TranscriptSpan" => "Span", "Video.audio" => "Track" }.freeze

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

def snake(key) = key.gsub(/[A-Z]/) { |letter| "_#{letter.downcase}" }

def comment(*texts) = texts.compact.map { |text| "# #{text}" }

def indent(lines, by = 2) = lines.map { |line| line.empty? ? line : (" " * by) + line }

# The properties of `schema`, the required ones first, in the order of `required`.
def ordered(schema)
  properties = schema.fetch("properties")
  (schema.fetch("required", []) | properties.keys).to_h { |key| [key, properties.fetch(key)] }
end

# The output classes, in Ruby and in RBS.
class OutputTypes
  attr_reader :ruby, :rbs

  def initialize(schemas)
    @schemas = schemas
    @ruby = []
    @rbs = []
    SESSION_OUTPUTS.each { |type, name| output(CLASSES.fetch(type), schemas.fetch(name)) }
  end

  private

  def output(name, schema)
    properties = schema.fetch("properties")
    return if name == "Images"
    raise "#{name}: neither a file nor images" unless properties.key?("file")

    if properties.dig("mediaType", "enum") == ["application/json"]
      json_output(name, schema)
    else
      file_output(name, schema)
    end
  end

  def json_output(name, schema)
    @nested = {}
    data("Content", @schemas.fetch(name))
    emit(name, "JsonOutput", schema["description"], [], ["def parse: () -> Content"])
  end

  def file_output(name, schema)
    @nested = {}
    fields = ordered(schema).except(*FILE_KEYS)
    readers = fields.flat_map do |key, property|
      [*comment(property["description"]), "attr_reader :#{snake(key)}"]
    end
    values = fields.map { |key, _| "@#{snake(key)} = #{value(name, schema, key, 'output')}" }
    types = fields.map do |key, property|
      "attr_reader #{snake(key)}: #{type(property, "#{name}.#{key}")}#{'?' unless schema['required'].include?(key)}"
    end
    ruby = [*readers, "", "def initialize(output, moves)", "  super", *indent(values), "end"]
    emit(name, "Output", schema["description"], ruby, types)
  end

  def emit(name, base, description, ruby, rbs)
    parts = @nested.values
    @ruby.push(*comment(description), "class #{name} < #{base}",
               *indent([*parts.flat_map { |part| part[:ruby] }, *([""] unless parts.empty? || ruby.empty?), *ruby]),
               "end", "")
    @rbs.push("class #{name} < #{base}", *indent([*parts.flat_map { |part| [*part[:rbs], ""] }, *rbs]), "end", "")
  end

  # Defines the Data class `name` of `schema` after those it holds.
  def data(name, schema)
    return if @nested.key?(name)

    fields = ordered(schema)
    values = fields.keys.map { |key| "#{snake(key)}: #{value(name, schema, key, 'json')}" }
    types = fields.map do |key, property|
      optional = "?" unless schema.fetch("required", []).include?(key)
      [snake(key), "#{type(property, "#{name}.#{key}")}#{optional}"]
    end
    members = fields.keys.map { |key| ":#{snake(key)}" }
    described = fields.filter_map do |key, property|
      "`#{snake(key)}`: #{property['description']}" if property["description"]
    end
    @nested[name] = {
      ruby: [*comment(schema["description"], *described),
             "#{name} = Data.define(#{members.join(', ')}) do",
             "  def self.from_json(json) = new(#{values.join(', ')})", "end"],
      rbs: ["class #{name} < Data", *indent(types.map { |key, type| "attr_reader #{key}: #{type}" }), "",
            "  def self.new: (#{types.map { |key, type| "#{key}: #{type}" }.join(', ')}) -> instance", "end"]
    }
  end

  # The code that reads the property `key` of `schema` from the Hash `json`.
  def value(name, schema, key, json)
    property = schema["properties"].fetch(key)
    value = "#{json}[:#{key}]"
    part = part_name(property, "#{name}.#{key}")
    return value unless part

    required = schema.fetch("required", []).include?(key)
    return "#{value}#{'&' unless required}.map { |v| #{part}.from_json(v) }" if property["type"] == "array"

    "#{"#{value} && " unless required}#{part}.from_json(#{value})"
  end

  # The Data class that holds `schema` or its items, nil for a plain value.
  def part_name(schema, path)
    schema = schema["items"] if schema["type"] == "array"
    if schema["$ref"]
      ref = ref_name(schema["$ref"])
      return if REFS.key?(ref)

      name = NESTED_NAMES.fetch(ref, ref)
      data(name, @schemas.fetch(ref))
    elsif schema["type"] == "object"
      name = NESTED_NAMES.fetch(path) { path.split(".").last.then { |key| key[0].upcase + key[1..] } }
      data(name, schema)
    end
    name
  end

  def type(schema, path)
    part = part_name(schema, path)
    return "Array[#{part || type(schema['items'], path)}]" if schema["type"] == "array"
    return part if part
    return "Kinds::#{field_type(path, schema)}" if schema["$ref"]
    return "Numeric" if schema["type"] == "number"

    types = Array(schema["type"])
    return "#{type(schema.merge('type' => (types - ['null']).first), path)}?" if types.include?("null")

    field_type(path, schema)
  end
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
              "?components: #{typed(alias_name, 'components')}?, " \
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
  table = { "default" => name }.merge(variants.values.to_h { |v| [v.fetch("key"), "#{name}#{v['name']}"] })
  results << "    #{kind.to_json} => { #{table.map { |key, value| "#{key}: Kinds::#{value}" }.join(', ')} }.freeze,"
  if variants.empty?
    methods << overloads(kind, alias_name, "?formats: #{typed(alias_name, 'formats')}?", "Kinds::#{name}")
    next
  end

  main, *others = formats.fetch("oneOf")
  keys = variants.values.map { |variant| variant.fetch("key") }
  alone = record("#{kind}: formats", main.merge("properties" => main.fetch("properties").except(*keys)))
  methods << overloads(kind, alias_name, "?formats: #{alone}", "Kinds::#{name}")
  variants.each_value do |variant|
    key = variant.fetch("key")
    own = [main, *others].find { |format| format.fetch("properties").key?(key) }
    own = record("#{kind}: formats", own.merge("required" => own.fetch("required", []) | [key]))
    methods << overloads(kind, alias_name, "formats: #{own}", "Kinds::#{name}#{variant['name']}")
  end
  union = "(#{table.values.map { |n| "Kinds::#{n}" }.join(' | ')})"
  methods << overloads(kind, alias_name, "?formats: #{typed(alias_name, 'formats')}?", union)
end

output_types = OutputTypes.new(schemas)
output_union = CLASSES.values

File.write(File.join(__dir__, "../lib/ggen/kinds.rb"), <<~RUBY)
  # frozen_string_literal: true

  # Generated from openapi.json by scripts/generate.rb.
  class GGen
    # The input keys of each kind that hold files.
    MEDIA_INPUTS = {
  #{media.join("\n")}
    }.freeze

  #{indent(output_types.ruby).join("\n")}
    # The class of each output type.
    OUTPUT_CLASSES = {
  #{CLASSES.map { |type, name| "    #{type.to_json} => #{name}," }.join("\n")}
    }.freeze
    private_constant :OUTPUT_CLASSES

    # The result of each kind, by its outputs.
    module Kinds
  #{classes.join("\n")}
    end

    # The result class of each kind under the default formats, and under each key of `formats` that changes it.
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
  #{indent(output_types.rbs).join("\n")}
    class Result
      type output = #{output_union.join(' | ')}
    end

    OUTPUT_CLASSES: Hash[String, #{output_union.map { |name| "singleton(#{name})" }.join(' | ')}]

    # The result of each kind, by its outputs, and the request of each kind: `<kind>_inputs`,
    # `<kind>_formats` and `<kind>_components`, with each run of other characters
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
