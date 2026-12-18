package providers

import (
	"fmt"
	"strings"
	"testing"

	"go.laravel.com/config"

	"halogenhq.dev/halogen/assistant"
)

func TestTheEnvironmentNamesTheProvider(t *testing.T) {
	for _, test := range []struct {
		env     map[string]string
		want    string
		problem string
	}{
		{map[string]string{"ANTHROPIC_API_KEY": "sk-ant", "OPENAI_API_KEY": "sk-proj"}, "<nil>", ""},
		{map[string]string{"AI_PROVIDER": "anthropic", "ANTHROPIC_API_KEY": "sk-ant"}, "*assistant.Anthropic", ""},
		{map[string]string{"AI_PROVIDER": " openai ", "OPENAI_API_KEY": "sk-proj", "OPENAI_MODEL": "gpt-6.2-mini"}, "*assistant.OpenAI", ""},
		{map[string]string{"AI_PROVIDER": "ollama", "OLLAMA_MODEL": "gpt-oss:20b"}, "*assistant.OpenAICompatible", ""},
		{map[string]string{"AI_PROVIDER": "anthropic"}, "", "ANTHROPIC_API_KEY isn't set"},
		{map[string]string{"AI_PROVIDER": "openai", "OPENAI_API_KEY": " "}, "", "OPENAI_API_KEY isn't set"},
		{map[string]string{"AI_PROVIDER": "ollama"}, "", "OLLAMA_MODEL isn't set"},
		{map[string]string{"AI_PROVIDER": "gemini"}, "", "none of anthropic, openai and ollama"},
	} {
		provider, err := FromEnv(config.NewEnv(test.env))
		switch {
		case test.problem != "" && (err == nil || !strings.Contains(err.Error(), test.problem)):
			t.Errorf("%v fails with %v, not %q", test.env, err, test.problem)
		case test.problem == "" && err != nil:
			t.Errorf("%v fails: %v", test.env, err)
		case test.problem == "" && typeName(provider) != test.want:
			t.Errorf("%v names %s, not %s", test.env, typeName(provider), test.want)
		}
	}
}

func typeName(provider assistant.TextProvider) string {
	if provider == nil {
		return "<nil>"
	}

	return fmt.Sprintf("%T", provider)
}
