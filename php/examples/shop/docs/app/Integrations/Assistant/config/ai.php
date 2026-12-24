<?php

declare(strict_types=1);

return [
    'providers' => [
        // #region integrations/assistant/gateway
        'anthropic' => [
            'driver' => 'anthropic',
            'key' => env('ANTHROPIC_API_KEY'),
            'url' => env('ANTHROPIC_URL', 'https://ai-gateway.example.com/v1'),
            'models' => ['text' => ['default' => 'claude-sonnet-5-5']],
        ],
        // #endregion integrations/assistant/gateway

        // #region integrations/assistant/providers-compatible-endpoint
        // Answers on Groq's endpoint, under the key that the app keeps for it.
        'groq-chat' => [
            'driver' => 'openai-compatible',
            'url' => 'https://api.groq.com/openai/v1',
            'key' => env('GROQ_API_KEY'),
            'models' => ['text' => ['default' => 'openai/gpt-oss-120b']],
        ],
        // #endregion integrations/assistant/providers-compatible-endpoint

        // #region integrations/assistant/providers-provider-for-each-user
        'store' => [
            'driver' => 'openai-compatible',
            'url' => 'http://ollama.internal:11434/v1',
            'key' => env('OLLAMA_API_KEY', ''),
            'models' => ['text' => ['default' => 'llama3.3']],
        ],
        // #endregion integrations/assistant/providers-provider-for-each-user

        // #region integrations/assistant/providers-provider-of-your-own
        'paused' => [
            'driver' => 'paused',
            'key' => '',
            'models' => ['text' => ['default' => 'notice']],
        ],
        // #endregion integrations/assistant/providers-provider-of-your-own
    ],
];
