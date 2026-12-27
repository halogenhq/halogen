<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

use Illuminate\Contracts\Events\Dispatcher;
use Illuminate\Support\Str;
use Laravel\Ai\Attributes\CacheInstructions;
use Laravel\Ai\Attributes\CacheToolDefinitions;
use Laravel\Ai\Contracts\Gateway\StepTextGateway;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Laravel\Ai\Enums\Lab;
use Laravel\Ai\Gateway\StepContext;
use Laravel\Ai\Gateway\StepResponse;
use Laravel\Ai\Gateway\TextGenerationOptions;
use Laravel\Ai\Messages\Message;
use Laravel\Ai\Streaming\Events\Error;
use Laravel\Ai\Streaming\Events\TextDelta;

/**
 * The model that answers a user, on a provider of the SDK's.
 *
 * @internal
 */
final readonly class Model
{
    // The wires that Halogen reads. A driver that the host adds to the SDK answers through its own gateway.
    public const array DRIVERS = ['anthropic', 'openai', 'openai-compatible'];

    public function __construct(private TextProvider $provider, private ?string $name, private Dispatcher $events) {}

    /** What keeps a provider from answering, or null. */
    public static function problem(TextProvider $provider): ?string
    {
        $driver = $provider->driver();
        if (! in_array($driver, self::DRIVERS, true)) {
            return Lab::tryFrom($driver) === null ? null : "the assistant doesn't speak to the driver [{$driver}]: use anthropic, openai or openai-compatible";
        }

        return self::lacksKey($provider) ? 'it has no key' : null;
    }

    public static function lacksKey(TextProvider $provider): bool
    {
        return in_array($provider->driver(), ['anthropic', 'openai'], true) && blank($provider->providerCredentials()['key'] ?? null);
    }

    /**
     * @param  list<Message>  $messages
     * @param  list<ModelTool>  $tools
     * @param  int|null  $maxTokens  How long the answer may get. The provider's own limit, unless set.
     *
     * @throws ProviderFailed
     */
    public function step(string $instructions, array $messages, array $tools, StepListener $listener, ?int $maxTokens = null): ModelAnswer
    {
        $gateway = match ($this->provider->driver()) {
            'anthropic' => new AnthropicWire($this->events, $listener),
            'openai' => new OpenAiWire($this->events, $listener),
            'openai-compatible' => new CompatibleWire($this->events, $listener),
            default => $this->ownGateway(),
        };
        $model = $this->name ?? rescue(fn (): string => $this->provider->defaultTextModel(), '', report: false);
        if ($model === '') {
            throw new ProviderFailed('The AI provider has no model.');
        }
        $events = $gateway->generateStreamStep(
            (string) Str::uuid7(), $this->provider, $model, $instructions, $messages, $tools, null,
            new TextGenerationOptions(maxTokens: $maxTokens, cacheInstructions: new CacheInstructions, cacheToolDefinitions: new CacheToolDefinitions),
            null, new StepContext,
        );
        foreach ($events as $event) {
            if ($event instanceof Error) {
                throw ProviderFailed::refused();
            }
            if ($event instanceof TextDelta && $event->delta !== '') {
                $listener->text($event->delta);
            }
        }
        if ($gateway instanceof AnthropicWire || $gateway instanceof OpenAiWire || $gateway instanceof CompatibleWire) {
            return $gateway->answer ?? throw ProviderFailed::ended();
        }
        $answer = $events->getReturn();
        if (! $answer instanceof StepResponse) {
            throw ProviderFailed::ended();
        }
        $listener->used($answer->usage->inputTokens, $answer->usage->outputTokens);
        $calls = [];
        foreach ($answer->toolCalls as $call) {
            $calls[] = new ModelCall($call->id, $call->name, $call->arguments);
        }

        return new ModelAnswer($answer->text, $calls, $answer->finishReason);
    }

    private function ownGateway(): StepTextGateway
    {
        $gateway = method_exists($this->provider, 'textGateway') ? $this->provider->textGateway() : null;

        return $gateway instanceof StepTextGateway ? $gateway : throw new ProviderFailed('The AI provider has no text gateway.');
    }
}
