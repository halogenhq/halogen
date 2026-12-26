package accountflows

import (
	"encoding/json/v2"
	"os"
	"testing"
)

func TestAThrottleCountsLoginsAsTheVectorsDo(t *testing.T) {
	file, err := os.ReadFile("../../../conformance/vectors/login-keys.json")
	if err != nil {
		t.Fatal(err)
	}
	var vectors struct {
		Same []struct {
			Login     string   `json:"login"`
			Spellings []string `json:"spellings"`
		} `json:"same"`
		Apart []string `json:"apart"`
	}
	if err := json.Unmarshal(file, &vectors); err != nil {
		t.Fatal(err)
	}
	for _, same := range vectors.Same {
		for _, spelling := range same.Spellings {
			if got, want := LoginKey(spelling), LoginKey(same.Login); got != want {
				t.Errorf("%+q counts as %+q, and %+q as %+q", spelling, got, same.Login, want)
			}
		}
	}
	logins := map[string]string{LoginKey(""): ""}
	for _, login := range vectors.Apart {
		key := LoginKey(login)
		if other, ok := logins[key]; ok {
			t.Errorf("%q and %q both count as %q", login, other, key)
		}
		logins[key] = login
	}
}
