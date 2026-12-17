// Package providers reads the assistant's provider from the environment,
// under the names that Laravel's AI SDK reads.
package providers

import (
	"cmp"
	"context"
	"fmt"
	"strings"

	"go.laravel.com/config"

	"halogenhq.dev/halogen/assistant"
)

// FromEnv returns the provider that AI_PROVIDER names, none when it's unset,
// even where a key is present, so that an application with a key for its own
// use never sends the panel's data by accident.
//
//	AI_PROVIDER	Reads	Model unless set
//	anthropic	ANTHROPIC_API_KEY, ANTHROPIC_MODEL, ANTHROPIC_BASE_URL	claude-sonnet-5-5
//	openai	OPENAI_API_KEY, OPENAI_MODEL, OPENAI_BASE_URL	gpt-6.2-sol
//	ollama	OLLAMA_URL, OLLAMA_MODEL, OLLAMA_API_KEY	none: the host names one
func FromEnv(env *config.Env) (assistant.TextProvider, error) {
	set := func(name string) string { return strings.TrimSpace(env.String(name)) }
	switch name := set("AI_PROVIDER"); name {
	case "":
		return nil, nil
	case "anthropic":
		key := set("ANTHROPIC_API_KEY")
		if key == "" {
			return nil, fmt.Errorf("AI_PROVIDER is anthropic, and ANTHROPIC_API_KEY isn't set")
		}
		provider := assistant.NewAnthropic(key)
		if model := set("ANTHROPIC_MODEL"); model != "" {
			provider.DefaultModel(model)
		}
		if url := set("ANTHROPIC_BASE_URL"); url != "" {
			provider.BaseURL(url)
		}

		return provider, nil
	case "openai":
		key := set("OPENAI_API_KEY")
		if key == "" {
			return nil, fmt.Errorf("AI_PROVIDER is openai, and OPENAI_API_KEY isn't set")
		}
		provider := assistant.NewOpenAI(key)
		if model := set("OPENAI_MODEL"); model != "" {
			provider.DefaultModel(model)
		}
		if url := set("OPENAI_BASE_URL"); url != "" {
			provider.BaseURL(url)
		}

		return provider, nil
	case "ollama":
		model := set("OLLAMA_MODEL")
		if model == "" {
			return nil, fmt.Errorf("AI_PROVIDER is ollama, and OLLAMA_MODEL isn't set")
		}
		provider := assistant.NewOpenAICompatible(cmp.Or(set("OLLAMA_URL"), "http://localhost:11434/v1")).DefaultModel(model)

		return provider.APIKey(set("OLLAMA_API_KEY")), nil
	default:
		return nil, fmt.Errorf("AI_PROVIDER is %q, which is none of anthropic, openai and ollama: name another endpoint in code with Provider(assistant.NewOpenAICompatible(url))", name)
	}
}

type fakeKey struct{}

// WithFake returns ctx in which a panel's assistant answers with provider,
// in place of its own: the test kit's fake.
func WithFake(ctx context.Context, provider assistant.TextProvider) context.Context {
	return context.WithValue(ctx, fakeKey{}, provider)
}

// Fake returns the provider that WithFake put on ctx, or nil.
func Fake(ctx context.Context) assistant.TextProvider {
	provider, _ := ctx.Value(fakeKey{}).(assistant.TextProvider)

	return provider
}
