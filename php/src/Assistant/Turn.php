<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Illuminate\Support\Collection;
use Laravel\Ai\Messages\AssistantMessage;
use Laravel\Ai\Messages\Message;
use Laravel\Ai\Messages\ToolResultMessage;
use Laravel\Ai\Messages\UserMessage;
use Laravel\Ai\Responses\Data\ToolCall;
use Laravel\Ai\Responses\Data\ToolResult;

/**
 * A turn of the conversation as the provider reads it: the user's words, what the model wrote, or the results of its calls.
 *
 * @internal
 */
final readonly class Turn
{
    /**
     * @param  'user'|'assistant'|'tool'  $role
     * @param  list<ToolTurn>  $calls
     * @param  list<CallResult>  $results
     * @param  list<array<string, mixed>>  $replay  The provider's own reasoning, which goes back within the run.
     */
    private function __construct(public string $role, public string $text = '', public array $calls = [], public array $results = [], public array $replay = []) {}

    public static function ofUser(string $text): self
    {
        return new self('user', $text);
    }

    /**
     * @param  list<ToolTurn>  $calls
     * @param  list<array<string, mixed>>  $replay
     */
    public static function ofModel(string $text, array $calls, array $replay = []): self
    {
        return new self('assistant', $text, $calls, replay: $replay);
    }

    /** @param list<CallResult> $results */
    public static function ofResults(array $results): self
    {
        return new self('tool', results: $results);
    }

    public static function read(Fields $turn): self
    {
        /** @var list<array<string, mixed>> $replay */
        $replay = array_values(array_filter($turn->list('replay'), is_array(...)));

        return match ($turn->text('role')) {
            'user' => self::ofUser($turn->text('text')),
            'tool' => self::ofResults(array_map(CallResult::read(...), $turn->each('results'))),
            default => self::ofModel($turn->text('text'), array_map(fn (Fields $call): ToolTurn => new ToolTurn($call->text('id'), $call->text('name'), $call->map('arguments')), $turn->each('calls')), $replay),
        };
    }

    public function emptied(): self
    {
        return new self($this->role, $this->text, $this->calls, array_map(fn (CallResult $result): CallResult => $result->emptied(), $this->results), $this->replay);
    }

    public function withoutReplay(): self
    {
        return new self($this->role, $this->text, $this->calls, $this->results);
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return array_filter([
            'role' => $this->role,
            'text' => $this->text,
            'calls' => array_map(fn (ToolTurn $call): array => ['id' => $call->id, 'name' => $call->name, 'arguments' => $call->arguments], $this->calls),
            'results' => array_map(fn (CallResult $result): array => $result->toArray(), $this->results),
            'replay' => $this->replay,
        ]);
    }

    /** @param array<string, string> $ids The provider's own ID of each call, by the panel's. */
    public function toMessage(array $ids): Message
    {
        return match ($this->role) {
            'user' => new UserMessage($this->text),
            'assistant' => new AssistantMessage(
                $this->text,
                new Collection(array_map(fn (ToolTurn $call): ToolCall => new ToolCall($ids[$call->id] ?? $call->id, $call->name, $call->arguments, $ids[$call->id] ?? $call->id), $this->calls)),
                $this->replay,
            ),
            'tool' => new ToolResultMessage(new Collection(array_map(
                fn (CallResult $result): ToolResult => new ToolResult($ids[$result->id] ?? $result->id, $result->name, [], $result->output, $ids[$result->id] ?? $result->id, failed: $result->hasFailed),
                $this->results,
            ))),
        };
    }
}
