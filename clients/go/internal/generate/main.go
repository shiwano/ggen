// Command generate writes kinds.go from openapi.json.
package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"go/format"
	"log"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"unicode"
)

type schema struct {
	Ref           string             `json:"$ref"`
	Type          json.RawMessage    `json:"type"`
	Format        string             `json:"format"`
	Enum          []json.RawMessage  `json:"enum"`
	Properties    map[string]*schema `json:"properties"`
	Required      []string           `json:"required"`
	Items         *schema            `json:"items"`
	OneOf         []*schema          `json:"oneOf"`
	Outputs       map[string]output  `json:"x-outputs"`
	FormatOutputs []formatOutputs    `json:"x-format-outputs"`
	MediaInputs   []string           `json:"x-media-inputs"`
	Discriminator *struct {
		Mapping map[string]string `json:"mapping"`
	} `json:"discriminator"`
}

type output struct {
	Type     string `json:"type"`
	Required bool   `json:"required"`
}

type formatOutputs struct {
	Name    string            `json:"name"`
	Outputs map[string]output `json:"outputs"`
}

// formatConditions documents, by x-format-outputs name, the formats that give those outputs.
var formatConditions = map[string]string{
	"Frames": "Formats.Images",
	"Frame":  "Formats.Image and Formats.Frame",
	"Audio":  "Formats.Audio",
}

var initialisms = map[string]string{
	"asr": "ASR", "bpm": "BPM", "cfg": "CFG", "dac": "DAC", "fps": "FPS", "id": "ID",
	"llm": "LLM", "rvq": "RVQ", "sha256": "SHA256", "url": "URL", "vae": "VAE",
}

var outputTypes = map[string]string{"image": "*Image", "images": "*Images", "audio": "*Audio", "video": "*Video"}

func main() {
	root := filepath.Join("..", "..")
	data, err := os.ReadFile(filepath.Join(root, "openapi.json"))
	if err != nil {
		log.Fatal(err)
	}
	var spec struct {
		Components struct {
			Schemas map[string]*schema `json:"schemas"`
		} `json:"components"`
	}
	if err := json.Unmarshal(data, &spec); err != nil {
		log.Fatal(err)
	}
	schemas := spec.Components.Schemas

	var b bytes.Buffer
	b.WriteString("// Code generated from openapi.json by internal/generate. DO NOT EDIT.\n\npackage ggen\n\nimport \"encoding/json\"\n\n")

	b.WriteString("// The server's error codes.\nconst (\n")
	for _, raw := range schemas["ErrorCode"].Enum {
		var code string
		if err := json.Unmarshal(raw, &code); err != nil {
			log.Fatal(err)
		}
		fmt.Fprintf(&b, "\tCode%s Code = %q\n", goName(strings.ToLower(code), "_"), code)
	}
	b.WriteString(")\n\n")

	mapping := schemas["JobRequest"].Discriminator.Mapping
	kinds := make([]string, 0, len(mapping))
	for kind := range mapping {
		if kind != "fetch" {
			kinds = append(kinds, kind)
		}
	}
	slices.Sort(kinds)

	b.WriteString("// The input keys of each kind that hold files.\nvar mediaInputs = map[string][]string{\n")
	for _, kind := range kinds {
		s := schemas[refName(mapping[kind])]
		fmt.Fprintf(&b, "\t%q: {", kind)
		for i, key := range s.MediaInputs {
			if i > 0 {
				b.WriteString(", ")
			}
			fmt.Fprintf(&b, "%q", key)
		}
		b.WriteString("},\n")
	}
	b.WriteString("}\n")

	for _, kind := range kinds {
		name := strings.TrimSuffix(refName(mapping[kind]), "Request")
		writeKind(&b, kind, name, schemas[refName(mapping[kind])])
	}

	source, err := format.Source(b.Bytes())
	if err != nil {
		log.Fatalf("%v\n%s", err, b.Bytes())
	}
	if err := os.WriteFile("kinds.go", source, 0o644); err != nil {
		log.Fatal(err)
	}
}

func writeKind(b *bytes.Buffer, kind, name string, s *schema) {
	props := s.Properties
	fmt.Fprintf(b, "\n// %s is a request of %q.\ntype %s struct {\n", name, kind, name)
	fmt.Fprintf(b, "\tInputs %sInputs `json:\"inputs\"`\n", name)
	fmt.Fprintf(b, "\tParams %sParams `json:\"params\"`\n", name)
	if formats := props["formats"]; formats != nil {
		fmt.Fprintf(b, "\tFormats %s `json:\"formats,omitzero\"`\n", formatsType(kind, formats))
	}
	fmt.Fprintf(b, "\tComponents %sComponents `json:\"components,omitzero\"`\n}\n", name)

	writeFields(b, name+"Inputs", fmt.Sprintf("the inputs of %q", kind), props["inputs"])
	writeFields(b, name+"Params", fmt.Sprintf("the params of %q; nil takes the default", kind), props["params"])

	fmt.Fprintf(b, "\n// %sComponents are the components of %q; nil takes the default.\ntype %sComponents struct {\n", name, kind, name)
	for _, key := range sortedKeys(props["components"].Properties) {
		ref := refName(props["components"].Properties[key].Ref)
		if ref != "Component" && ref != "ComponentWithLoras" {
			log.Fatalf("%s: components.%s: unexpected %s", kind, key, ref)
		}
		fmt.Fprintf(b, "\t%s *%s `json:\"%s,omitempty\"`\n", goName(key, ""), ref, key)
	}
	b.WriteString("}\n")

	outputs := map[string]string{}
	conditions := map[string][]string{}
	for key, o := range s.Outputs {
		outputs[key] = outputTypes[o.Type]
		conditions[key] = append(conditions[key], "Formats.Video, the default")
	}
	for _, f := range s.FormatOutputs {
		condition, ok := formatConditions[f.Name]
		if !ok {
			log.Fatalf("%s: unsupported x-format-outputs %s", kind, f.Name)
		}
		for key, o := range f.Outputs {
			if t, ok := outputs[key]; ok && t != outputTypes[o.Type] {
				log.Fatalf("%s: output %s has more than one type", kind, key)
			}
			outputs[key] = outputTypes[o.Type]
			conditions[key] = append(conditions[key], condition)
		}
	}
	fmt.Fprintf(b, "\n// %sResult is the result of %q.", name, kind)
	if s.FormatOutputs != nil {
		b.WriteString(" Only the outputs of its formats are set.")
	}
	fmt.Fprintf(b, "\ntype %sResult struct {\n", name)
	for _, key := range sortedKeys(outputs) {
		if s.FormatOutputs != nil {
			fmt.Fprintf(b, "\t// %s is set with %s.\n", goName(key, ""), strings.Join(conditions[key], ", or "))
		}
		fmt.Fprintf(b, "\t%s %s\n", goName(key, ""), outputs[key])
	}
	fmt.Fprintf(b, "\t// Request is the request as run, with defaults and the seed filled in.\n\tRequest %s\n}\n", name)

	fmt.Fprintf(b, "\nfunc (%s) kind() string { return %q }\n", name, kind)
	fmt.Fprintf(b, "\nfunc (r %s) encode() (json.RawMessage, error) { return withKind(r.kind(), r) }\n", name)
	fmt.Fprintf(b, "\nfunc (%s) newResult(r *Result) (*%sResult, error) {\n\tresult := &%sResult{}\n", name, name, name)
	fmt.Fprintf(b, "\tif err := json.Unmarshal(r.Request, &result.Request); err != nil {\n\t\treturn nil, err\n\t}\n")
	for _, key := range sortedKeys(outputs) {
		fmt.Fprintf(b, "\tresult.%s, _ = r.Outputs[%q].(%s)\n", goName(key, ""), key, outputs[key])
	}
	b.WriteString("\treturn result, nil\n}\n")
}

func writeFields(b *bytes.Buffer, typeName, doc string, s *schema) {
	fmt.Fprintf(b, "\n// %s are %s.\ntype %s struct {\n", typeName, doc, typeName)
	for _, key := range sortedKeys(s.Properties) {
		required := slices.Contains(s.Required, key)
		goType, slice := fieldType(typeName+"."+key, s.Properties[key])
		tag := key
		if !required {
			tag += ",omitempty"
			if !slice {
				goType = "*" + goType
			}
		}
		fmt.Fprintf(b, "\t%s %s `json:\"%s\"`\n", goName(key, ""), goType, tag)
	}
	b.WriteString("}\n")
}

func fieldType(path string, s *schema) (string, bool) {
	var typ string
	_ = json.Unmarshal(s.Type, &typ)
	switch typ {
	case "integer":
		if s.Format == "int64" {
			return "int64", false
		}
		return "int", false
	case "number":
		return "float64", false
	case "string":
		return "string", false
	case "boolean":
		return "bool", false
	case "array":
		switch {
		case refName(s.Items.Ref) == "MediaRef":
			return "[]Media", true
		case refName(s.Items.Ref) == "GuideMedia":
			return "[]GuideMedia", true
		case len(s.Items.OneOf) == 2 && s.Items.OneOf[1].Properties["frames"] != nil:
			return "[]VideoInput", true
		}
	}
	log.Fatalf("%s: unsupported schema", path)
	return "", false
}

func formatsType(kind string, s *schema) string {
	if len(s.OneOf) == 4 {
		return "VideoFormats"
	}
	switch keys := sortedKeys(s.Properties); {
	case slices.Equal(keys, []string{"audio"}):
		return "AudioFormats"
	case slices.Equal(keys, []string{"image"}):
		return "ImageFormats"
	}
	log.Fatalf("%s: unsupported formats", kind)
	return ""
}

// goName turns camelCase, or words split by sep, into an exported Go name.
func goName(key, sep string) string {
	var words []string
	if sep != "" {
		words = strings.Split(key, sep)
	} else {
		start := 0
		for i, r := range key {
			if i > 0 && unicode.IsUpper(r) {
				words = append(words, key[start:i])
				start = i
			}
		}
		words = append(words, key[start:])
	}
	var name strings.Builder
	for _, word := range words {
		lower := strings.ToLower(word)
		if initialism, ok := initialisms[lower]; ok {
			name.WriteString(initialism)
		} else {
			name.WriteString(strings.ToUpper(lower[:1]) + lower[1:])
		}
	}
	return name.String()
}

func refName(ref string) string {
	return ref[strings.LastIndex(ref, "/")+1:]
}

func sortedKeys[V any](m map[string]V) []string {
	keys := make([]string, 0, len(m))
	for key := range m {
		keys = append(keys, key)
	}
	slices.Sort(keys)
	return keys
}
