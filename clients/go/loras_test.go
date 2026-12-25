package ggen

import (
	"encoding/json"
	"testing"
)

func TestEmptyLorasAreSent(t *testing.T) {
	for want, loras := range map[string][]Lora{`{}`: nil, `{"loras":[]}`: {}} {
		got, err := json.Marshal(ComponentWithLoras{Loras: loras})
		if err != nil || string(got) != want {
			t.Errorf("got %s, %v; want %s", got, err, want)
		}
	}
}
