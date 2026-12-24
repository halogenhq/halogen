<?php

declare(strict_types=1);

namespace Docs\Integrations\Assistant;

// #region integrations/assistant/providers-provider-of-your-own
use Generator;
use Illuminate\Support\Str;
use Laravel\Ai\Contracts\Gateway\StepTextGateway;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Laravel\Ai\Gateway\StepContext;
use Laravel\Ai\Gateway\StepResponse;
use Laravel\Ai\Gateway\TextGenerationOptions;
use Laravel\Ai\Responses\Data\FinishReason;
use Laravel\Ai\Responses\Data\Meta;
use Laravel\Ai\Responses\Data\TextUsage;
use Laravel\Ai\Streaming\Events\TextDelta;

/** Answers every message with a notice while the store renews its contract with its AI provider. */
final class Paused implements StepTextGateway
{
    private const string NOTICE = 'The assistant is paused until Monday.';

    public function generateStreamStep(string $invocationId, TextProvider $provider, string $model, ?string $instructions, array $messages, array $tools, ?array $schema, ?TextGenerationOptions $options, ?int $timeout, StepContext $stepContext): Generator
    {
        yield new TextDelta((string) Str::uuid7(), 'notice', self::NOTICE, now()->getTimestamp());

        return $this->notice();
    }

    public function generateTextStep(TextProvider $provider, string $model, ?string $instructions, array $messages, array $tools, ?array $schema, ?TextGenerationOptions $options, ?int $timeout, StepContext $stepContext): StepResponse
    {
        return $this->notice();
    }

    private function notice(): StepResponse
    {
        return new StepResponse(self::NOTICE, [], FinishReason::Stop, new TextUsage(0, 0), new Meta('paused', 'paused'));
    }
}
// #endregion integrations/assistant/providers-provider-of-your-own
