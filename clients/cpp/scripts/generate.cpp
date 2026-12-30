// Writes the generated files of this package from openapi.json. Usage: generate <openapi.json> <package directory>
#include <algorithm>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <map>
#include <nlohmann/json.hpp>
#include <set>
#include <sstream>

namespace {

using json = nlohmann::json;

const std::string BANNER = "// Generated from openapi.json by scripts/generate.cpp.\n// clang-format off\n";

// The names and comments that do not follow from openapi.json.
const std::map<std::string, std::string> OVERRIDES{
    {"SessionVideoOutput.audio", "AudioTrack"},
    {"not transcript", "not a transcript"},
    {"not embedding", "not an embedding"},
    {"doc Box", "The region [x0, x1) × [y0, y1) in an image, in pixels."},
    {"doc Detection", "An object found in an image."},
    {"doc TranscriptSpan",
     "A part of a transcript: a word, a character, a tokenizer piece or a speaker's turn by the family and the "
     "language."},
};

std::string override_or(const std::string& key, const std::string& fallback) {
  auto found = OVERRIDES.find(key);
  return found == OVERRIDES.end() ? fallback : found->second;
}

std::string ref_name(const json& ref) {
  auto text = ref.get<std::string>();
  return text.substr(text.rfind('/') + 1);
}

std::string quoted(const std::string& text) { return json(text).dump(); }

std::string snake(const std::string& key) {
  std::string name;
  for (char c : key) {
    if (c >= 'A' && c <= 'Z') {
      name += '_';
      name += static_cast<char>(c - 'A' + 'a');
    } else {
      name += c;
    }
  }
  return name;
}

std::string pascal(const std::string& key) {
  std::string name;
  bool upper = true;
  for (char c : key) {
    if (c == '_') {
      upper = true;
      continue;
    }
    name += upper && c >= 'a' && c <= 'z' ? static_cast<char>(c - 'a' + 'A') : c;
    upper = false;
  }
  return name;
}

std::string comment(const std::string& indent, const std::string& text) {
  std::string out;
  std::string line = indent + "//";
  std::istringstream words(text);
  for (std::string word; words >> word;) {
    if (line.size() + 1 + word.size() > 120) {
      out += line + "\n";
      line = indent + "//";
    }
    line += " " + word;
  }
  return text.empty() ? "" : out + line + "\n";
}

struct Field {
  std::string key;
  std::string name;
  std::string type;
  bool nullable = false;
  bool required = false;
  std::string doc;

  std::string declared() const {
    if (nullable || !required) return "std::optional<" + type + ">";
    return type;
  }
};

struct Struct {
  std::string name;
  std::string doc;
  std::vector<Field> fields;
};

struct OutputType {
  std::string type;
  // The struct of its contents, empty when they are not JSON.
  std::string content;
};

class Generator {
 public:
  explicit Generator(json schemas) : schemas_(std::move(schemas)) { read_outputs(); }

  std::string header() const {
    std::ostringstream out;
    out << BANNER
        << "#pragma once\n\n#include <array>\n#include <cstdint>\n#include <nlohmann/json.hpp>\n#include <optional>\n"
           "#include <string>\n#include <vector>\n\nnamespace ggen {\n\nusing json = nlohmann::json;\n\n";
    for (const auto& s : structs_) {
      out << comment("", s.doc) << "struct " << s.name << " {\n";
      for (const auto& f : s.fields)
        out << comment("  ", f.doc) << "  " << f.declared() << " " << f.name << init(f) << ";\n";
      out << "\n  bool operator==(const " << s.name << "&) const = default;\n};\n\n";
    }
    for (const auto& s : structs_) {
      out << "void to_json(json& j, const " << s.name << "& value);\nvoid from_json(const json& j, " << s.name
          << "& value);\n";
    }
    out << "\n"
        << comment("", "What an `Output` has by its `type`." + summaries_) << "class OutputContents {\n public:\n";
    for (const auto& f : fields_) {
      out << comment("  ", f.doc) << "  std::optional<" << f.type << "> " << f.name << ";\n";
    }
    out << "\n";
    for (const auto& o : outputs_) {
      if (o.content.empty()) continue;
      out << comment("  ", "Parses the file of an output of type `" + o.type + "`.") << "  " << o.content << " read_"
          << o.type << "() const;\n";
    }
    out << "\n private:\n  friend class Output;\n  OutputContents() = default;\n"
           "  OutputContents(const OutputContents&) = default;\n  OutputContents(OutputContents&&) = default;\n"
           "  OutputContents& operator=(const OutputContents&) = default;\n"
           "  OutputContents& operator=(OutputContents&&) = default;\n};\n\n}  // namespace ggen\n";
    return out.str();
  }

  std::string source() const {
    std::ostringstream out;
    out << BANNER << "#include \"session.hpp\"\n\nnamespace ggen {\n\n";
    for (const auto& s : structs_) {
      out << "void to_json(json& j, const " << s.name << "& value) {\n  j = json::object();\n";
      for (const auto& f : s.fields) {
        auto member = "value." + f.name;
        auto target = "j[" + quoted(f.key) + "]";
        if (f.declared() == f.type) {
          out << "  " << target << " = " << member << ";\n";
        } else {
          if (f.required) out << "  " << target << " = nullptr;\n";
          out << "  if (" << member << ") " << target << " = *" << member << ";\n";
        }
      }
      out << "}\n\nvoid from_json(const json& j, " << s.name << "& value) {\n";
      for (const auto& f : s.fields) {
        auto key = quoted(f.key);
        out << "  value." << f.name << " = ";
        if (f.declared() == f.type) {
          out << "j.at(" << key << ").get<" << f.type << ">();\n";
        } else if (f.required) {
          out << "j.at(" << key << ").is_null() ? std::nullopt : std::optional(j.at(" << key << ").get<" << f.type
              << ">());\n";
        } else {
          out << "detail::optional_of<" << f.type << ">(j, " << key << ");\n";
        }
      }
      out << "}\n\n";
    }
    for (const auto& o : outputs_) {
      if (o.content.empty()) continue;
      out << o.content << " OutputContents::read_" << o.type << "() const {\n  return detail::read_output(*this, "
          << quoted(o.type) << ", " << quoted(override_or("not " + o.type, "not " + o.type)) << ").get<" << o.content
          << ">();\n}\n\n";
    }
    out << "namespace detail {\n\nvoid read_contents(const json& output, OutputContents& contents) {\n";
    for (const auto& f : fields_) {
      out << "  contents." << f.name << " = optional_of<" << f.type << ">(output, " << quoted(f.key) << ");\n";
    }
    out << "}\n\nnamespace {\n\n"
           "const std::map<std::string, std::vector<std::string>, std::less<>> MEDIA_INPUTS{\n";
    for (const auto& [kind, ref] : schemas_.at("JobRequest").at("discriminator").at("mapping").items()) {
      if (kind == "fetch") continue;
      out << "    {" << quoted(kind) << ", {";
      const char* separator = "";
      for (const auto& key : schemas_.at(ref_name(ref)).at("x-media-inputs")) {
        out << separator << key.dump();
        separator = ", ";
      }
      out << "}},\n";
    }
    out << "};\n\n"
           "}  // namespace\n\n"
           "const std::vector<std::string>* media_inputs(std::string_view kind) {\n"
           "  auto found = MEDIA_INPUTS.find(kind);\n"
           "  return found == MEDIA_INPUTS.end() ? nullptr : &found->second;\n"
           "}\n\n"
           "}  // namespace detail\n\n}  // namespace ggen\n";
    return out.str();
  }

  std::string test_source() const {
    std::ostringstream out;
    out << BANNER
        << "#include \"support.hpp\"\n\nnamespace support {\n\nggen::json metadata(const ggen::Output& output) {\n"
           "  ggen::json m{{\"type\", output.type}, {\"mediaType\", output.media_type}};\n";
    for (const auto& f : fields_) {
      out << "  if (output." << f.name << ") m[" << quoted(f.key) << "] = *output." << f.name << ";\n";
    }
    out << "  return m;\n}\n\nggen::json read_contents(const ggen::Output& output) {\n";
    for (const auto& o : outputs_) {
      if (o.content.empty()) continue;
      out << "  if (output.type == " << quoted(o.type) << ") return output.read_" << o.type << "();\n";
    }
    out << "  throw std::runtime_error(output.type + \" has no contents to read\");\n}\n\n}  // namespace support\n";
    return out.str();
  }

 private:
  static std::string init(const Field& f) {
    auto type = f.declared();
    if (type == "int" || type == "std::int64_t" || type == "double") return " = 0";
    if (type == "bool") return " = false";
    return type.starts_with("std::array<") ? "{}" : "";
  }

  void read_outputs() {
    const std::set<std::string> file_keys{"name", "type", "mediaType", "size", "sha256", "file", "items"};
    std::map<std::string, std::vector<std::string>> holders;
    std::map<std::string, std::vector<std::pair<std::string, std::string>>> details;
    for (const auto& [type, ref] : schemas_.at("SessionOutput").at("discriminator").at("mapping").items()) {
      auto name = ref_name(ref);
      const auto& schema = schemas_.at(name);
      const auto& media_types = schema.at("properties").at("mediaType").at("enum");
      auto stem = name.substr(7, name.size() - 13);
      if (std::find(media_types.begin(), media_types.end(), "application/json") != media_types.end()) {
        outputs_.push_back({type, stem});
        add_struct(stem, schemas_.at(stem), "The contents of a `" + type + "` output.");
        continue;
      }
      outputs_.push_back({type, ""});
      if (schema.contains("description")) summaries_ += " `" + type + "`: " + schema["description"].get<std::string>();
      for (auto f : read_fields(name, stem, schema)) {
        if (file_keys.contains(f.key)) continue;
        holders[f.key].push_back(type);
        if (!f.doc.empty()) details[f.key].emplace_back(type, f.doc);
        auto known = std::find_if(fields_.begin(), fields_.end(), [&](const Field& k) { return k.key == f.key; });
        if (known == fields_.end()) {
          fields_.push_back(f);
        } else if (known->type != f.type) {
          throw std::runtime_error(name + "." + f.key + ": " + f.type + " here, " + known->type + " in another output");
        }
      }
    }
    for (auto& f : fields_) {
      f.doc = "Of `";
      const auto& types = holders[f.key];
      for (std::size_t i = 0; i < types.size(); ++i) {
        f.doc += (i == 0 ? "" : i + 1 == types.size() ? "` and `" : "`, `") + types[i];
      }
      f.doc += "`.";
      for (const auto& [type, doc] : details[f.key]) f.doc += (types.size() == 1 ? " " : " For `" + type + "`: ") + doc;
    }
  }

  void add_struct(const std::string& name, const json& schema, const std::string& doc) {
    if (std::any_of(structs_.begin(), structs_.end(), [&](const Struct& s) { return s.name == name; })) return;
    auto fields = read_fields(name, name, schema);
    structs_.push_back({name, doc, std::move(fields)});
  }

  std::vector<Field> read_fields(const std::string& schema_name, const std::string& stem, const json& schema) {
    std::vector<Field> fields;
    const auto& properties = schema.at("properties");
    std::vector<std::string> keys = schema.value("required", std::vector<std::string>());
    auto required = keys.size();
    for (const auto& [key, property] : properties.items()) {
      if (std::find(keys.begin(), keys.end(), key) == keys.end()) keys.push_back(key);
    }
    for (std::size_t i = 0; i < keys.size(); ++i) {
      if (keys[i] == "items") continue;
      const auto& property = properties.at(keys[i]);
      Field f;
      f.key = keys[i];
      f.name = snake(f.key);
      f.required = i < required;
      f.doc = property.value("description", std::string());
      if (f.doc.empty() && property.contains("enum") && property["enum"].size() == 1) {
        f.doc = "`" + property["enum"][0].get<std::string>() + "`.";
      }
      f.type = type_of(property, schema_name + "." + f.key, stem + pascal(f.key), f.nullable);
      fields.push_back(std::move(f));
    }
    return fields;
  }

  std::string type_of(const json& schema, const std::string& path, const std::string& nested, bool& nullable) {
    if (schema.contains("$ref")) {
      auto name = ref_name(schema["$ref"]);
      add_struct(name, schemas_.at(name), override_or("doc " + name, schemas_.at(name).value("description", "")));
      return name;
    }
    if (schema.contains("oneOf") && schema["oneOf"].size() == 2) {
      for (std::size_t i = 0; i < 2; ++i) {
        if (schema["oneOf"][i].value("type", json()) != "null") continue;
        nullable = true;
        return type_of(schema["oneOf"][1 - i], path, nested, nullable);
      }
    }
    json type = schema.value("type", json());
    if (type.is_array() && type.size() == 2 && type[1] == "null") {
      nullable = true;
      type = type[0];
    }
    if (type == "object" && schema.contains("properties")) {
      auto name = override_or(path, nested);
      add_struct(name, schema,
                 schema.value("description", "The `" + path.substr(path.rfind('.') + 1) + "` of an output."));
      return name;
    }
    if (type == "string") return "std::string";
    if (type == "boolean") return "bool";
    if (type == "number") return "double";
    if (type == "integer") return schema.value("format", "") == "int64" ? "std::int64_t" : "int";
    if (type == "array") {
      bool nullable_item = false;
      auto item = type_of(schema.at("items"), path, nested, nullable_item);
      if (!nullable_item) {
        auto min = schema.value("minItems", -1);
        if (min >= 0 && min == schema.value("maxItems", -2)) {
          return "std::array<" + item + ", " + std::to_string(min) + ">";
        }
        return "std::vector<" + item + ">";
      }
    }
    throw std::runtime_error(path + ": unsupported schema");
  }

  json schemas_;
  std::vector<OutputType> outputs_;
  // Those that a struct holds come before it.
  std::vector<Struct> structs_;
  // The descriptions of the outputs that are not JSON.
  std::string summaries_;
  // Their fields.
  std::vector<Field> fields_;
};

}  // namespace

int main(int argc, char** argv) {
  if (argc != 3) {
    std::cerr << "usage: generate <openapi.json> <package directory>\n";
    return 2;
  }
  try {
    std::ifstream in(argv[1]);
    Generator generator(json::parse(in).at("components").at("schemas"));
    std::filesystem::path root(argv[2]);
    std::ofstream(root / "include/ggen/outputs.g.hpp", std::ios::binary) << generator.header();
    std::ofstream(root / "src/kinds.g.cpp", std::ios::binary) << generator.source();
    std::ofstream(root / "test/outputs.g.cpp", std::ios::binary) << generator.test_source();
  } catch (const std::exception& e) {
    std::cerr << e.what() << "\n";
    return 1;
  }
  return 0;
}
