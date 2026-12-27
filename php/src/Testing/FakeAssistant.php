<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Closure;
use Generator;
use Halogen\Assistant\Assistant;
use Halogen\Assistant\Model\ModelTool;
use Halogen\Assistant\Model\ProviderFailed;
use Halogen\Assistant\ProviderSource;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Events\Dispatcher;
use Illuminate\Support\Str;
use Laravel\Ai\Contracts\Gateway\StepTextGateway;
use Laravel\Ai\Contracts\Providers\TextProvider;
use Laravel\Ai\Gateway\StepContext;
use Laravel\Ai\Gateway\StepResponse;
use Laravel\Ai\Gateway\TextGenerationOptions;
use Laravel\Ai\Messages\Message;
use Laravel\Ai\Messages\ToolResultMessage;
use Laravel\Ai\Providers\OpenAiCompatibleProvider;
use Laravel\Ai\Responses\Data\FinishReason;
use Laravel\Ai\Responses\Data\Meta;
use Laravel\Ai\Responses\Data\TextUsage;
use Laravel\Ai\Responses\Data\ToolCall;
use Laravel\Ai\Streaming\Events\TextDelta;
use LogicException;
use PHPUnit\Framework\Assert;

/**
 * Answers for the assistant of every panel in place of its provider, one reply for each step, with no network and no key. A
 * step that no reply answers fails its answer and the test.
 */
final class FakeAssistant extends ProviderSource implements StepTextGateway
{
    /** @var list<Reply> */
    private array $script;

    /** @var list<array{instructions: string, messages: list<Message>, tools: list<string>, text: string, maxTokens: int|null}> */
    private array $sent = [];

    private int $calls = 0;

    private bool $isOver = false;

    /** @internal */
    public function __construct(private readonly Dispatcher $events, Reply ...$script)
    {
        $this->script = array_values($script);
    }

    /** Adds the answers of the next steps. */
    public function script(Reply ...$replies): self
    {
        array_push($this->script, ...array_values($replies));

        return $this;
    }

    /** Asserts that a step sent the text to the provider: in its instructions, its messages or what the tools answered. */
    public function assertPrompted(string $text): self
    {
        Assert::assertTrue($this->holds($text), "No step sent [{$text}] to the provider.");

        return $this;
    }

    /** Asserts that no step sent the text to the provider. */
    public function assertNotPrompted(string $text): self
    {
        Assert::assertFalse($this->holds($text), "A step sent [{$text}] to the provider.");

        return $this;
    }

    /** @param list<string> $tools The names of the tools that the last step offered, in their order. */
    public function assertOffered(array $tools): self
    {
        Assert::assertSame($tools, array_last($this->sent)['tools'] ?? []);

        return $this;
    }

    /** @param int|null $tokens How long the last step let the answer get, or null for the provider's own limit. */
    public function assertLimited(?int $tokens): self
    {
        Assert::assertSame($tokens, array_last($this->sent)['maxTokens'] ?? null);

        return $this;
    }

    public function assertSteps(int $count): self
    {
        Assert::assertCount($count, $this->sent, 'The assistant asked the provider for another number of steps.');

        return $this;
    }

    /**
     * What each step sent to the provider.
     *
     * @internal
     *
     * @return list<array{instructions: string, messages: list<string|null>}>
     */
    public function sent(): array
    {
        return array_map(fn (array $sent): array => ['instructions' => $sent['instructions'], 'messages' => array_map(fn (Message $message): ?string => $message->content, $sent['messages'])], $this->sent);
    }

    /** @internal */
    public function assertScripted(): void
    {
        Assert::assertFalse($this->isOver, 'The assistant asked for a step that no Reply answers: add one to the script.');
    }

    /** @internal */
    public function of(Assistant $assistant, Authenticatable $user): TextProvider
    {
        return (new OpenAiCompatibleProvider(['driver' => 'halogen-fake', 'name' => 'fake', 'key' => '', 'models' => ['text' => ['default' => 'fake']]], $this->events))->useTextGateway($this);
    }

    /** @internal */
    public function generateTextStep(TextProvider $provider, string $model, ?string $instructions, array $messages, array $tools, ?array $schema, ?TextGenerationOptions $options, ?int $timeout, StepContext $stepContext): StepResponse
    {
        throw new LogicException('The assistant streams each step.');
    }

    /** @internal */
    public function generateStreamStep(string $invocationId, TextProvider $provider, string $model, ?string $instructions, array $messages, array $tools, ?array $schema, ?TextGenerationOptions $options, ?int $timeout, StepContext $stepContext): Generator
    {
        /** @var list<Message> $messages */
        $this->sent[] = [
            'instructions' => (string) $instructions,
            'messages' => $messages,
            'tools' => array_values(array_map(fn ($tool): string => $tool instanceof ModelTool ? $tool->name() : '', $tools)),
            'text' => $instructions."\n".json_encode(array_map(fn (Message $message): array => (array) $message, $messages), JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE),
            'maxTokens' => $options?->maxTokens,
        ];
        $reply = array_shift($this->script);
        if ($reply === null) {
            $this->isOver = true;

            throw new LogicException('No Reply answers this step.');
        }
        if ($reply->status !== null) {
            throw new ProviderFailed('The provider failed.', $reply->status);
        }
        if ($reply->text !== '') {
            yield new TextDelta((string) Str::uuid7(), 'text', $reply->text, 0);
        }
        if ($reply->during !== null) {
            ($reply->during)();
        }

        return new StepResponse(
            $reply->text,
            array_map(fn (array $call): ToolCall => new ToolCall('fake-'.++$this->calls, $call[0], $call[1] instanceof Closure ? $call[1](self::lastResult($messages)) : $call[1]), $reply->calls),
            $reply->calls === [] ? FinishReason::Stop : FinishReason::ToolCalls,
            new TextUsage($reply->input, $reply->output),
            new Meta('fake', 'fake'),
        );
    }

    /**
     * @param  list<Message>  $messages
     * @return array<string, mixed>
     */
    private static function lastResult(array $messages): array
    {
        $last = array_last(array_filter($messages, fn (Message $message): bool => $message instanceof ToolResultMessage));
        $result = $last instanceof ToolResultMessage ? $last->toolResults->last()?->result : null;
        $result = is_string($result) ? json_decode($result, associative: true) : $result;

        /** @var array<string, mixed> */
        return is_array($result) ? $result : [];
    }

    private function holds(string $text): bool
    {
        // As the text is in the JSON of a tool's result, which the messages hold as a string.
        $escaped = substr((string) json_encode($text, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE), 1, -1);

        return array_any($this->sent, fn (array $sent): bool => str_contains($sent['text'], $text) || str_contains($sent['text'], $escaped) || str_contains($sent['text'], addslashes($escaped)));
    }
}
