// Writes src/kinds.g.cpp from openapi.json. Usage: generate <openapi.json> <kinds.g.cpp>
#include <fstream>
#include <iostream>
#include <map>
#include <nlohmann/json.hpp>
#include <sstream>

int main(int argc, char** argv) {
  if (argc != 3) {
    std::cerr << "usage: generate <openapi.json> <kinds.g.cpp>\n";
    return 2;
  }
  std::ifstream in(argv[1]);
  auto schemas = nlohmann::json::parse(in).at("components").at("schemas");
  std::map<std::string, std::vector<std::string>> kinds;
  for (const auto& [kind, ref] : schemas.at("JobRequest").at("discriminator").at("mapping").items()) {
    if (kind == "fetch") continue;
    auto name = ref.get<std::string>().substr(ref.get<std::string>().rfind('/') + 1);
    kinds[kind] = schemas.at(name).at("x-media-inputs").get<std::vector<std::string>>();
  }
  std::ostringstream out;
  out << "// Generated from openapi.json by scripts/generate.cpp.\n"
         "#include \"session.hpp\"\n\n"
         "namespace ggen::detail {\n\n"
         "namespace {\n\n"
         "const std::map<std::string, std::vector<std::string>, std::less<>> MEDIA_INPUTS{\n";
  for (const auto& [kind, keys] : kinds) {
    out << "    {" << nlohmann::json(kind).dump() << ", {";
    for (std::size_t i = 0; i < keys.size(); ++i) out << (i ? ", " : "") << nlohmann::json(keys[i]).dump();
    out << "}},\n";
  }
  out << "};\n\n"
         "}  // namespace\n\n"
         "const std::vector<std::string>* media_inputs(std::string_view kind) {\n"
         "  auto found = MEDIA_INPUTS.find(kind);\n"
         "  return found == MEDIA_INPUTS.end() ? nullptr : &found->second;\n"
         "}\n\n"
         "}  // namespace ggen::detail\n";
  std::ofstream(argv[2], std::ios::binary) << out.str();
  return 0;
}
