package ggen

import (
	"bytes"
	"encoding/json"
	"maps"
	"path/filepath"
)

// Request is a job request whose result is R: a generated kind such as Krea2ImageGenerate, or Raw.
type Request[R any] interface {
	kind() string
	encode() (json.RawMessage, error)
	newResult(*Result) (R, error)
}

// Raw is a request of any kind with the keys of the request JSON. A string in a media input is a file path.
type Raw struct {
	Kind       string
	Inputs     map[string]any
	Formats    map[string]any
	Components map[string]any
}

func (r Raw) kind() string { return r.Kind }

func (r Raw) encode() (json.RawMessage, error) {
	inputs := make(map[string]any, len(r.Inputs))
	media := mediaInputs[r.Kind]
	for key, value := range r.Inputs {
		for _, m := range media {
			if key == m {
				value = mediaRef(value)
			}
		}
		inputs[key] = value
	}
	request := map[string]any{"kind": r.Kind, "inputs": inputs}
	if r.Formats != nil {
		request["formats"] = r.Formats
	}
	if r.Components != nil {
		request["components"] = r.Components
	}
	return json.Marshal(request)
}

func (Raw) newResult(r *Result) (*Result, error) { return r, nil }

func mediaRef(value any) any {
	switch v := value.(type) {
	case string:
		return map[string]string{"path": v}
	case []string:
		refs := make([]any, len(v))
		for i, path := range v {
			refs[i] = mediaRef(path)
		}
		return refs
	case []any:
		refs := make([]any, len(v))
		for i, item := range v {
			refs[i] = mediaRef(item)
		}
		return refs
	case []map[string]any:
		refs := make([]any, len(v))
		for i, item := range v {
			refs[i] = mediaRef(item)
		}
		return refs
	case map[string]any:
		frames, hasFrames := v["frames"]
		audio := v["audio"]
		if !hasFrames && audio == nil {
			return v
		}
		ref := make(map[string]any, len(v))
		maps.Copy(ref, v)
		if hasFrames {
			ref["frames"] = mediaRef(frames)
		}
		if audio != nil {
			ref["audio"] = mediaRef(audio)
		}
		return ref
	}
	return value
}

// FetchRequest downloads the components Kind loads, the defaults with any of Components in their
// place. It is sent as {"kind": "fetch", "model": {"kind", "components"}}, with "verify": true when
// Verify is set.
type FetchRequest struct {
	Kind       string                        `json:"kind"`
	Components map[string]ComponentWithLoras `json:"components,omitempty"`
	// Verify computes the SHA-256 of each weight already in the model dirs instead of trusting its
	// record.
	Verify bool `json:"-"`
}

// Model is a kind with the components that replace its defaults.
type Model struct {
	Kind       string                        `json:"kind"`
	Components map[string]ComponentWithLoras `json:"components,omitempty"`
}

// absolutePaths makes each path in the media inputs of request absolute against the current
// directory.
func absolutePaths(kind string, request json.RawMessage) (json.RawMessage, error) {
	media := mediaInputs[kind]
	if len(media) == 0 {
		return request, nil
	}
	var fields, inputs map[string]json.RawMessage
	if err := json.Unmarshal(request, &fields); err != nil {
		return nil, err
	}
	if err := json.Unmarshal(fields["inputs"], &inputs); err != nil {
		return nil, err
	}
	for _, key := range media {
		raw, ok := inputs[key]
		if !ok {
			continue
		}
		var value any
		d := json.NewDecoder(bytes.NewReader(raw))
		d.UseNumber()
		if err := d.Decode(&value); err != nil {
			return nil, err
		}
		if err := absolutePath(value); err != nil {
			return nil, err
		}
		encoded, err := json.Marshal(value)
		if err != nil {
			return nil, err
		}
		inputs[key] = encoded
	}
	encoded, err := json.Marshal(inputs)
	if err != nil {
		return nil, err
	}
	fields["inputs"] = encoded
	return json.Marshal(fields)
}

func absolutePath(value any) error {
	switch v := value.(type) {
	case []any:
		for _, item := range v {
			if err := absolutePath(item); err != nil {
				return err
			}
		}
	case map[string]any:
		for key, item := range v {
			if path, ok := item.(string); ok && key == "path" && path != "" {
				abs, err := filepath.Abs(path)
				if err != nil {
					return err
				}
				v[key] = abs
			} else if err := absolutePath(item); err != nil {
				return err
			}
		}
	}
	return nil
}

// Component is a model file. Leave File empty for the registered default.
type Component struct {
	// File is a path relative to a model dir.
	File string `json:"file,omitempty"`
	// SHA256 is checked when the file is downloaded from URL.
	SHA256 string `json:"sha256,omitempty"`
	// URL is the HTTP or HTTPS source used when File is missing.
	URL string `json:"url,omitempty"`
}

// ComponentWithLoras is a Component with LoRA adapters applied in order. Nil Loras are the
// registered default ones; empty Loras are none.
type ComponentWithLoras struct {
	File   string `json:"file,omitempty"`
	SHA256 string `json:"sha256,omitempty"`
	URL    string `json:"url,omitempty"`
	Loras  []Lora `json:"loras,omitzero"`
}

// Lora is a LoRA adapter. A nil Strength is 1.
type Lora struct {
	File     string   `json:"file"`
	SHA256   string   `json:"sha256,omitempty"`
	URL      string   `json:"url,omitempty"`
	Strength *float64 `json:"strength,omitempty"`
}

// withKind encodes v, a JSON object, with "kind" first.
func withKind(kind string, v any) (json.RawMessage, error) {
	body, err := json.Marshal(v)
	if err != nil {
		return nil, err
	}
	name, _ := json.Marshal(kind)
	var b bytes.Buffer
	b.WriteString(`{"kind":`)
	b.Write(name)
	if len(body) > 2 {
		b.WriteByte(',')
	}
	b.Write(body[1:])
	return b.Bytes(), nil
}
