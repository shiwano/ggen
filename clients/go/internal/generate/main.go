// Command generate writes kinds.go from openapi.json.
package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"go/format"
	"log"
	"maps"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"unicode"
)

type schema struct {
	Ref           string             `json:"$ref"`
	Description   string             `json:"description"`
	Default       json.RawMessage    `json:"default"`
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
	Key     string            `json:"key"`
	Outputs map[string]output `json:"outputs"`
}

var initialisms = map[string]string{
	"asr": "ASR", "bpm": "BPM", "cfg": "CFG", "dac": "DAC", "dtype": "DType", "fps": "FPS", "id": "ID",
	"llm": "LLM", "rvq": "RVQ", "sha256": "SHA256", "url": "URL", "vae": "VAE",
}

// componentTypes maps the schemas generated as Go types to their names; addOutputs adds those of
// the outputs' contents.
var componentTypes = map[string]string{
	"Health": "Health", "HealthDevice": "HealthDevice", "LoadedSession": "LoadedSession", "LogRecord": "LogRecord",
	"MediaRef": "Media", "GuideMedia": "GuideMedia", "VideoInput": "VideoInput",
	"Take": "Take", "VoiceReference": "VoiceReference", "Point": "Point", "Box": "Box",
}

// objectTypes names the types of the objects inside an output's metadata, by Go name and JSON key.
var objectTypes = map[string]string{"Video.audio": "AudioTrack"}

// docs documents the types, by Go name, and their fields, by Go name and JSON key, in place of the
// descriptions of the schemas.
var docs = map[string]string{
	"Health":                "Health is the state of the server.",
	"Health.device":         "Device is the Index of the device in Devices that runs jobs.",
	"Health.loaded":         "Loaded is the loaded model, or nil.",
	"HealthDevice":          "HealthDevice is a device of the session's backend. Memory is in bytes.",
	"LoadedSession":         "LoadedSession is the model configuration a session holds.",
	"LoadedSession.variant": "Variant is empty for the family's default variant.",
	"LogRecord":             "LogRecord is one line of a job log.",
	"Media":                 "Media is an input file: Path in a request. The request of a result has Upload, the uploaded\ncontent the session ran with, in its place.",
	"GuideMedia":            "GuideMedia is an input file placed at a frame.",
	"Media.path":            "",
	"GuideMedia.path":       "",
	"VideoInput.path":       "",
	"TranscriptSpan":        "TranscriptSpan is a part of a transcript. Start and End are seconds from the start of the audio.",
	"Detection":             "Detection is an object found in an image: its region, the name of its class and a score from 0 to 1.",
	"Point":                 "Point is a pixel in an image.",
	"Point.foreground":      "Foreground is whether the pixel belongs to the subject; nil is true.",
	"Box":                   "Box is the region [X0, X1) × [Y0, Y1) in an image.",
	"Take":                  "Take is an earlier take: its Text and its Audio.",
	"VoiceReference":        "VoiceReference is a voice sample: its Audio and what it says, Text.",
	"VideoInput":            "VideoInput is a WebM file at Path, or Frames with FPS and an optional Audio. Path becomes Upload\nlike a Media's.",
	"Image":                 "Image is a PNG image.",
	"Audio":                 "Audio is a WAV or Ogg Vorbis file.",
	"Video":                 "Video is a WebM file of Count frames.",
	"Video.audio":           "Audio is the audio track, or nil.",
	"AudioTrack":            "AudioTrack is the audio track of a Video.",
	"VideoFormats":          "VideoFormats are the output formats of a video operation; set at most one of Video, Images,\nImage, Audio and Raster. Video \"webm\", the default, gives the video with its audio inside, and\nFrames gives those 0-based frames beside it, as PNG. Images \"png\" gives every frame. Image \"png\"\nwith Frame gives only that 0-based frame. A negative frame counts from the end: -1 is the last. Audio, \"wav\" or\n\"ogg\", gives the audio alone, of an operation with audio. Raster \"f32\" gives the float32 values of\nevery frame, of an operation with a raster.",
}

// outputTypes maps the type of an output to its Go type; addOutputs fills it.
var outputTypes = map[string]string{}

// fileFields are the properties of an output that File holds.
var fileFields = []string{"name", "type", "mediaType", "size", "sha256", "file"}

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

	addOutputs(schemas)
	for _, key := range sortedKeys(componentTypes) {
		writeComponent(&b, schemas, componentTypes[key], schemas[key], sortedKeys)
	}
	writeOutputs(&b, schemas)

	mapping := schemas["JobRequest"].Discriminator.Mapping
	kinds := make([]string, 0, len(mapping))
	for kind := range mapping {
		if kind != "fetch" {
			kinds = append(kinds, kind)
		}
	}
	slices.Sort(kinds)

	writeFormats(&b, schemas, kinds)

	b.WriteString("\n// The input keys of each kind that hold files.\nvar mediaInputs = map[string][]string{\n")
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
	if formats := props["formats"]; formats != nil {
		fmt.Fprintf(b, "\tFormats %s `json:\"formats,omitzero\"`\n", formatsType(kind, formats))
	}
	fmt.Fprintf(b, "\tComponents %sComponents `json:\"components,omitzero\"`\n}\n", name)

	writeFields(b, name+"Inputs", fmt.Sprintf("the inputs of %q; nil takes the default", kind), props["inputs"])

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
		condition := formatCondition(props["formats"], f.Key)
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
		if len(conditions[key]) <= len(s.FormatOutputs) {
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
	if name, ok := componentTypes[refName(s.Ref)]; s.Ref != "" && ok {
		return name, false
	}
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
		if name, ok := componentTypes[refName(s.Items.Ref)]; ok {
			return "[]" + name, true
		}
		if item, slice := fieldType(path, s.Items); !slice {
			return "[]" + item, true
		}
	}
	log.Fatalf("%s: unsupported schema", path)
	return "", false
}

// writeComponent writes a struct with the properties of s and of each branch of its oneOf; a
// property that is not required by s itself is omitted when empty.
func writeComponent(b *bytes.Buffer, schemas map[string]*schema, name string, s *schema, order func(map[string]*schema) []string) {
	props := map[string]*schema{}
	mergeProperties(schemas, name, s, props)
	writeDoc(b, "\n", typeDoc(name, s))
	fmt.Fprintf(b, "type %s struct {\n", name)
	for _, key := range order(props) {
		writeDoc(b, "\t", fieldDoc(name+"."+key, props[key]))
		goType, nullable := componentFieldType(schemas, name+"."+key, props[key])
		tag := key
		if !slices.Contains(s.Required, key) {
			if nullable {
				log.Fatalf("%s.%s: optional and nullable", name, key)
			}
			tag += ",omitempty"
			if _, ok := componentTypes[refName(props[key].Ref)]; ok || props[key].Default != nil {
				goType = "*" + goType
			}
		}
		fmt.Fprintf(b, "\t%s %s `json:\"%s\"`\n", goName(key, ""), goType, tag)
	}
	b.WriteString("}\n")
}

func mergeProperties(schemas map[string]*schema, path string, s *schema, props map[string]*schema) {
	if s.Ref != "" {
		mergeProperties(schemas, path, schemas[refName(s.Ref)], props)
		return
	}
	for key, p := range s.Properties {
		if prev, ok := props[key]; ok && prev != p {
			log.Fatalf("%s.%s: defined by more than one branch", path, key)
		}
		props[key] = p
	}
	for _, branch := range s.OneOf {
		mergeProperties(schemas, path, branch, props)
	}
}

// componentFieldType returns the Go type of a property of a component type, and whether it may be
// null.
func componentFieldType(schemas map[string]*schema, path string, s *schema) (string, bool) {
	if s.Ref != "" {
		if name, ok := componentTypes[refName(s.Ref)]; ok {
			return name, false
		}
		return componentFieldType(schemas, path, schemas[refName(s.Ref)])
	}
	if len(s.OneOf) == 2 && string(s.OneOf[0].Type) == `"null"` {
		goType, _ := componentFieldType(schemas, path, s.OneOf[1])
		return "*" + goType, true
	}
	var types []string
	if json.Unmarshal(s.Type, &types) == nil && len(types) == 2 && types[1] == "null" {
		typ, _ := json.Marshal(types[0])
		goType, _ := componentFieldType(schemas, path, &schema{Type: typ})
		return "*" + goType, true
	}
	var typ string
	_ = json.Unmarshal(s.Type, &typ)
	if typ == "array" {
		goType, _ := componentFieldType(schemas, path, s.Items)
		return "[]" + goType, false
	}
	goType, _ := fieldType(path, s)
	return goType, false
}

// addOutputs adds the types of the session's outputs to outputTypes, and those of their contents and
// of what they refer to to componentTypes.
func addOutputs(schemas map[string]*schema) {
	var refer func(s *schema)
	refer = func(s *schema) {
		if name := refName(s.Ref); s.Ref != "" && componentTypes[name] == "" {
			if schemas[name].Properties != nil {
				componentTypes[name] = name
			}
			refer(schemas[name])
		}
		for _, p := range s.Properties {
			refer(p)
		}
		for _, branch := range s.OneOf {
			refer(branch)
		}
		if s.Items != nil {
			refer(s.Items)
		}
	}
	for typ, ref := range schemas["SessionOutput"].Discriminator.Mapping {
		s := schemas[refName(ref)]
		name := outputName(ref)
		outputTypes[typ] = "*" + name
		if isContent(s) {
			componentTypes[name] = name + "Content"
			docs[name+"Content"] = fmt.Sprintf("%sContent is the contents of %s.", name, withArticle(name))
			s = schemas[name]
		}
		refer(s)
	}
}

func outputName(ref string) string {
	return strings.TrimSuffix(strings.TrimPrefix(refName(ref), "Session"), "Output")
}

func isContent(s *schema) bool {
	return s.Properties["file"] != nil && len(s.Properties["mediaType"].Enum) == 1 &&
		string(s.Properties["mediaType"].Enum[0]) == `"application/json"`
}

// writeOutputs writes the type of each output, but Images, and newOutput, which gives one by type.
func writeOutputs(b *bytes.Buffer, schemas map[string]*schema) {
	mapping := schemas["SessionOutput"].Discriminator.Mapping
	for _, typ := range sortedKeys(mapping) {
		name, s := outputName(mapping[typ]), schemas[refName(mapping[typ])]
		switch {
		case s.Properties["items"] != nil:
		case isContent(s):
			fmt.Fprintf(b, "\n// %s is a JSON file of %sContent.\ntype %s struct{ File }\n", name, withArticle(name), name)
			fmt.Fprintf(b, "\n// Read reads and parses the file.\n")
			fmt.Fprintf(b, "func (o *%s) Read() (*%sContent, error) { return readContent[%sContent](&o.File) }\n", name, name, name)
		default:
			writeMetadata(b, schemas, name, s)
		}
		fmt.Fprintf(b, "\nfunc (*%s) output() {}\n", name)
	}
	b.WriteString("\n// newOutput returns an empty output of a type, or nil for an unknown one.\n")
	b.WriteString("func newOutput(typ string) Output {\n\tswitch typ {\n")
	for _, typ := range sortedKeys(mapping) {
		fmt.Fprintf(b, "\tcase %q:\n\t\treturn &%s{}\n", typ, outputName(mapping[typ]))
	}
	b.WriteString("\t}\n\treturn nil\n}\n\n")
}

// writeMetadata writes an output with its metadata: an absent object is nil, another absent property
// the zero value.
func writeMetadata(b *bytes.Buffer, schemas map[string]*schema, name string, s *schema) {
	objects := map[string]*schema{}
	writeDoc(b, "\n", typeDoc(name, s))
	fmt.Fprintf(b, "type %s struct {\n\tFile\n", name)
	for _, key := range metadataKeys(s) {
		if slices.Contains(fileFields, key) {
			continue
		}
		p, path := s.Properties[key], name+"."+key
		writeDoc(b, "\t", fieldDoc(path, p))
		var goType string
		if p.Properties != nil {
			if goType = objectTypes[path]; goType == "" {
				goType = name + goName(key, "")
			}
			objects[goType] = p
		} else {
			goType, _ = componentFieldType(schemas, path, p)
		}
		_, component := componentTypes[refName(p.Ref)]
		if !slices.Contains(s.Required, key) && (p.Properties != nil || component) {
			goType = "*" + goType
		}
		fmt.Fprintf(b, "\t%s %s\n", goName(key, ""), goType)
	}
	b.WriteString("}\n")
	for _, goType := range sortedKeys(objects) {
		writeComponent(b, schemas, goType, objects[goType], func(map[string]*schema) []string {
			return metadataKeys(objects[goType])
		})
	}
}

// metadataKeys are the required properties in the schema's order, then the others.
func metadataKeys(s *schema) []string {
	optional := slices.DeleteFunc(sortedKeys(s.Properties), func(key string) bool {
		return slices.Contains(s.Required, key)
	})
	return append(slices.Clone(s.Required), optional...)
}

func typeDoc(name string, s *schema) string {
	if doc, ok := docs[name]; ok || s.Description == "" {
		return doc
	}
	return name + " is " + strings.ToLower(s.Description[:1]) + s.Description[1:]
}

func fieldDoc(path string, s *schema) string {
	if doc, ok := docs[path]; ok {
		return doc
	}
	return s.Description
}

func writeDoc(b *bytes.Buffer, indent, doc string) {
	if indent == "\n" {
		b.WriteString(indent)
		indent = ""
	}
	if doc != "" {
		fmt.Fprintf(b, "%s// %s\n", indent, strings.ReplaceAll(doc, "\n", "\n// "))
	}
}

func withArticle(name string) string {
	if strings.ContainsRune("AEIOUaeiou", rune(name[0])) {
		return "an " + name
	}
	return "a " + name
}

func formatsType(kind string, s *schema) string {
	if s.OneOf != nil {
		return "VideoFormats"
	}
	if len(s.Properties) != 1 {
		log.Fatalf("%s: unsupported formats", kind)
	}
	return goName(sortedKeys(s.Properties)[0], "") + "Formats"
}

// formatCondition is the fields of formats to set for the outputs of its key: the key's, and the
// others its branch requires with it.
func formatCondition(formats *schema, key string) string {
	fields := []string{"Formats." + goName(key, "")}
	for _, branch := range formats.OneOf {
		if slices.Contains(branch.Required, key) {
			for _, other := range branch.Required {
				if other != key {
					fields = append(fields, "Formats."+goName(other, ""))
				}
			}
		}
	}
	return strings.Join(fields, " and ")
}

// writeFormats writes the types that formatsType names; VideoFormats has the keys of every branch.
func writeFormats(b *bytes.Buffer, schemas map[string]*schema, kinds []string) {
	mapping := schemas["JobRequest"].Discriminator.Mapping
	types := map[string]map[string]*schema{}
	for _, kind := range kinds {
		formats := schemas[refName(mapping[kind])].Properties["formats"]
		if formats == nil {
			continue
		}
		name := formatsType(kind, formats)
		if types[name] == nil {
			types[name] = map[string]*schema{}
		}
		for _, s := range append([]*schema{formats}, formats.OneOf...) {
			maps.Copy(types[name], s.Properties)
		}
	}
	for _, name := range sortedKeys(types) {
		doc := docs[name]
		if doc == "" {
			key := sortedKeys(types[name])[0]
			doc = fmt.Sprintf("%s are the formats of %s output. %s is %s.", name, withArticle(key), goName(key, ""), choices(types[name][key]))
		}
		writeDoc(b, "\n", doc)
		fmt.Fprintf(b, "type %s struct {\n", name)
		for _, key := range sortedKeys(types[name]) {
			goType, slice := fieldType(name+"."+key, types[name][key])
			tag := "omitempty"
			switch {
			case slice:
				tag = "omitzero"
			case goType != "string":
				goType = "*" + goType
			}
			fmt.Fprintf(b, "\t%s %s `json:\"%s,%s\"`\n", goName(key, ""), goType, key, tag)
		}
		b.WriteString("}\n")
	}
}

// choices lists the values of s, its default first.
func choices(s *schema) string {
	list := []string{string(s.Default) + ", the default"}
	for _, value := range s.Enum {
		if string(value) != string(s.Default) {
			list = append(list, "or "+string(value))
		}
	}
	return strings.Join(list, ", ")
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
			name.WriteString(strings.ToUpper(lower[:1]))
			name.WriteString(lower[1:])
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
