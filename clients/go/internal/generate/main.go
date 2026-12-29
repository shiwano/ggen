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
	Name    string            `json:"name"`
	Outputs map[string]output `json:"outputs"`
}

// formatConditions documents, by x-format-outputs name, the formats that give those outputs.
var formatConditions = map[string]string{
	"VideoFrames": "Formats.Frames",
	"Frames":      "Formats.Images",
	"Frame":       "Formats.Image and Formats.Frame",
	"Audio":       "Formats.Audio",
	"Raster":      "Formats.Raster",
}

var initialisms = map[string]string{
	"asr": "ASR", "bpm": "BPM", "cfg": "CFG", "dac": "DAC", "fps": "FPS", "id": "ID",
	"llm": "LLM", "rvq": "RVQ", "sha256": "SHA256", "url": "URL", "vae": "VAE",
}

// componentTypes maps the schemas generated as Go types to their names.
var componentTypes = map[string]string{
	"Health": "Health", "HealthDevice": "HealthDevice", "LoadedSession": "LoadedSession", "LogRecord": "LogRecord",
	"MediaRef": "Media", "GuideMedia": "GuideMedia", "VideoInput": "VideoInput",
	"Take": "Take", "VoiceReference": "VoiceReference",
	"Transcript": "TranscriptContent", "TranscriptSpan": "TranscriptSpan", "Beats": "BeatsContent",
	"Intrinsics": "IntrinsicsContent", "Embedding": "EmbeddingContent",
	"Detections": "DetectionsContent", "Detection": "Detection",
	"Shots": "ShotsContent", "Shot": "Shot",
	"Tracks": "TracksContent", "ObjectTrack": "ObjectTrack", "TrackedBox": "TrackedBox",
	"Poses": "PosesContent", "Pose": "Pose", "Keypoint": "Keypoint",
	"Faces": "FacesContent", "Face": "Face", "Landmark": "Landmark",
	"Caption": "CaptionContent",
	"Classes": "ClassesContent", "ClassScore": "ClassScore",
	"Trajectories": "TrajectoriesContent", "Trajectory": "Trajectory", "TrackedPoint": "TrackedPoint",
	"Cameras": "CamerasContent", "Camera": "Camera",
	"Point": "Point", "Box": "Box",
}

// docs documents the component types, by Go name, and their fields, by Go name and JSON key.
var docs = map[string]string{
	"Health":                           "Health is the state of the server.",
	"Health.device":                    "Device is the Index of the device in Devices that runs jobs.",
	"Health.loaded":                    "Loaded is the loaded model, or nil.",
	"HealthDevice":                     "HealthDevice is a device of the session's backend. Memory is in bytes.",
	"LoadedSession":                    "LoadedSession is the model configuration a session holds.",
	"LoadedSession.variant":            "Variant is empty for the family's default variant.",
	"LogRecord":                        "LogRecord is one line of a job log.",
	"Media":                            "Media is an input file: Path in a request. The request of a result has Upload, the uploaded\ncontent the session ran with, in its place.",
	"GuideMedia":                       "GuideMedia is an input file placed at a frame.",
	"TranscriptContent":                "TranscriptContent is the contents of a Transcript.",
	"TranscriptContent.language":       "Language is the language's code, or nil when no speech was heard.",
	"TranscriptContent.spans":          "Spans are the parts in order: words, characters or tokenizer pieces by family and language.",
	"TranscriptSpan":                   "TranscriptSpan is a part of a transcript. Start and End are seconds from the start of the audio.",
	"BeatsContent":                     "BeatsContent is the contents of a Beats.",
	"IntrinsicsContent":                "IntrinsicsContent is the contents of an Intrinsics.",
	"IntrinsicsContent.matrix":         "Matrix is the 3×3 camera matrix in pixels, row by row; the top-left pixel is centered at (0.5, 0.5).",
	"EmbeddingContent":                 "EmbeddingContent is the contents of an Embedding.",
	"EmbeddingContent.vector":          "Vector has unit length: the dot product of two vectors is their cosine similarity.",
	"DetectionsContent":                "DetectionsContent is the contents of a Detections.",
	"DetectionsContent.detections":     "Detections are the objects found, by descending score.",
	"Detection":                        "Detection is an object found in an image: its region, the name of its class and a score from 0 to 1.",
	"ShotsContent":                     "ShotsContent is the contents of a Shots.",
	"ShotsContent.fps":                 "FPS is the frame rate of the video.",
	"ShotsContent.shots":               "Shots are the shots, in order.",
	"Shot":                             "Shot is the frames [Start, End) of a video.",
	"TracksContent":                    "TracksContent is the contents of a Tracks.",
	"TracksContent.fps":                "FPS is the frame rate of the video.",
	"TracksContent.tracks":             "Tracks are the objects, by ID.",
	"ObjectTrack":                      "ObjectTrack is an object followed through a video: the name of its class and its boxes, by frame.",
	"TrackedBox":                       "TrackedBox is where an object is in a frame of a video, with a score from 0 to 1.",
	"PosesContent":                     "PosesContent is the contents of a Poses.",
	"PosesContent.poses":               "Poses are the people, in the order of the boxes given.",
	"Pose":                             "Pose is a person in an image.",
	"Pose.keypoints":                   "Keypoints are the 133 of COCO-WholeBody in its order.",
	"Keypoint":                         "Keypoint is a point of a body, in pixels from the top left of the image. At a score of 0 or below, X and Y have no meaning.",
	"FacesContent":                     "FacesContent is the contents of a Faces.",
	"FacesContent.faces":               "Faces are the faces found, by descending score.",
	"Face":                             "Face is a face found in an image.",
	"Face.landmarks":                   "Landmarks are, in order, the subject's right eye, left eye, nose tip, right mouth corner and left mouth corner.",
	"Face.score":                       "Score is from 0 to 1.",
	"Landmark":                         "Landmark is a point of a face, in pixels from the top left of the image.",
	"CaptionContent":                   "CaptionContent is the contents of a Caption.",
	"CaptionContent.text":              "Text says what the image or video shows, in English.",
	"ClassesContent":                   "ClassesContent is the contents of a Classes.",
	"ClassesContent.classes":           "Classes are every class of the model, by descending score.",
	"ClassScore":                       "ClassScore is how likely a class is.",
	"ClassScore.label":                 "Label is the name of the class.",
	"ClassScore.score":                 "Score is from 0 to 1. Those of all classes add up to 1.",
	"TrajectoriesContent":              "TrajectoriesContent is the contents of a Trajectories.",
	"TrajectoriesContent.fps":          "FPS is the frame rate of the video.",
	"TrajectoriesContent.trajectories": "Trajectories are one for each point given, in its order.",
	"Trajectory":                       "Trajectory is where a point goes through a video.",
	"Trajectory.positions":             "Positions are one for each frame.",
	"TrackedPoint":                     "TrackedPoint is where a point is in a frame of a video, in pixels from the top left.",
	"TrackedPoint.visible":             "Visible is whether the point is in sight. Where it is not, its place is a guess.",
	"CamerasContent":                   "CamerasContent is the contents of a Cameras.",
	"CamerasContent.fps":               "FPS is the frame rate of the video.",
	"CamerasContent.cameras":           "Cameras are one for each frame.",
	"Camera":                           "Camera is the camera that a frame of a video was taken with.",
	"Camera.intrinsics":                "Intrinsics is the 3×3 camera matrix in pixels, row by row, with the center of the top-left pixel at (0.5, 0.5).",
	"Camera.extrinsics":                "Extrinsics is the 3×4 matrix [R | t], row by row: the point p of the world is at R p + t from the camera, X to the right, Y down and Z forward.",
	"Point":                            "Point is a pixel in an image.",
	"Point.foreground":                 "Foreground is whether the pixel belongs to the subject; nil is true.",
	"Box":                              "Box is the region [X0, X1) × [Y0, Y1) in an image.",
	"Take":                             "Take is an earlier take: its Text and its Audio.",
	"VoiceReference":                   "VoiceReference is a voice sample: its Audio and what it says, Text.",
	"VideoInput":                       "VideoInput is a WebM file at Path, or Frames with FPS and an optional Audio. Path becomes Upload\nlike a Media's.",
}

var outputTypes = map[string]string{"image": "*Image", "images": "*Images", "audio": "*Audio", "video": "*Video", "transcript": "*Transcript", "beats": "*Beats",
	"raster": "*Raster", "intrinsics": "*Intrinsics", "embedding": "*Embedding", "detections": "*Detections", "shots": "*Shots", "tracks": "*Tracks",
	"poses":        "*Poses",
	"faces":        "*Faces",
	"caption":      "*Caption",
	"classes":      "*Classes",
	"trajectories": "*Trajectories",
	"cameras":      "*Cameras",
}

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

	for _, key := range sortedKeys(componentTypes) {
		writeComponent(&b, schemas, componentTypes[key], schemas[key])
	}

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
func writeComponent(b *bytes.Buffer, schemas map[string]*schema, name string, s *schema) {
	props := map[string]*schema{}
	mergeProperties(schemas, name, s, props)
	doc, ok := docs[name]
	if !ok {
		log.Fatalf("%s: no doc", name)
	}
	fmt.Fprintf(b, "\n// %s\ntype %s struct {\n", strings.ReplaceAll(doc, "\n", "\n// "), name)
	for _, key := range sortedKeys(props) {
		if doc, ok := docs[name+"."+key]; ok {
			fmt.Fprintf(b, "\t// %s\n", doc)
		}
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

func formatsType(kind string, s *schema) string {
	if len(s.OneOf) >= 3 {
		return "VideoFormats"
	}
	switch keys := sortedKeys(s.Properties); {
	case slices.Equal(keys, []string{"audio"}):
		return "AudioFormats"
	case slices.Equal(keys, []string{"image"}):
		return "ImageFormats"
	case slices.Equal(keys, []string{"transcript"}):
		return "TranscriptFormats"
	case slices.Equal(keys, []string{"beats"}):
		return "BeatsFormats"
	case slices.Equal(keys, []string{"raster"}):
		return "RasterFormats"
	case slices.Equal(keys, []string{"embedding"}):
		return "EmbeddingFormats"
	case slices.Equal(keys, []string{"detections"}):
		return "DetectionsFormats"
	case slices.Equal(keys, []string{"shots"}):
		return "ShotsFormats"
	case slices.Equal(keys, []string{"tracks"}):
		return "TracksFormats"
	case slices.Equal(keys, []string{"poses"}):
		return "PosesFormats"
	case slices.Equal(keys, []string{"faces"}):
		return "FacesFormats"
	case slices.Equal(keys, []string{"caption"}):
		return "CaptionFormats"
	case slices.Equal(keys, []string{"classes"}):
		return "ClassesFormats"
	case slices.Equal(keys, []string{"trajectories"}):
		return "TrajectoriesFormats"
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
