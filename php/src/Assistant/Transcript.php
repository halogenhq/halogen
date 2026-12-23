<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Closure;
use Halogen\Http\Catalog;
use Halogen\Schema\AbortChunk;
use Halogen\Schema\Absent;
use Halogen\Schema\ConversationMessageMetadata;
use Halogen\Schema\ConversationPart;
use Halogen\Schema\ErrorChunk;
use Halogen\Schema\FinishChunk;
use Halogen\Schema\FinishStepChunk;
use Halogen\Schema\Map;
use Halogen\Schema\MessageChunk;
use Halogen\Schema\MessageMetadataChunk;
use Halogen\Schema\Proposal;
use Halogen\Schema\StartStepChunk;
use Halogen\Schema\StepStartMessagePart;
use Halogen\Schema\TextDeltaChunk;
use Halogen\Schema\TextEndChunk;
use Halogen\Schema\TextMessagePart;
use Halogen\Schema\TextStartChunk;
use Halogen\Schema\TextState;
use Halogen\Schema\ToolApproval;
use Halogen\Schema\ToolApprovalRequestChunk;
use Halogen\Schema\ToolApprovalResponseChunk;
use Halogen\Schema\ToolCallState;
use Halogen\Schema\ToolInputAvailableChunk;
use Halogen\Schema\ToolMessagePart;
use Halogen\Schema\ToolOutput;
use Halogen\Schema\ToolOutputAvailableChunk;
use Halogen\Schema\ToolOutputDeniedChunk;
use Halogen\Schema\ToolOutputErrorChunk;

/**
 * An answer's parts, with the chunks of the UI message stream that each change of them gives. The run writes through it,
 * and a stream that replays or follows the row reaches the same parts through `advance()`, so a reader builds the same
 * message either way.
 *
 * @internal
 */
final class Transcript
{
    // A stored answer doesn't say where a step ended, so a reader of its row closes one when the next starts, or at the end.
    private bool $inStep = false;

    /** @param list<ConversationPart> $parts */
    public function __construct(public private(set) array $parts = []) {}

    /**
     * Brings the transcript to a later state of the same answer.
     *
     * @param  list<ConversationPart>  $parts
     * @return list<MessageChunk>
     */
    public function advance(array $parts): array
    {
        $chunks = [];
        // A step's new calls show before what became of each, as the run gave them.
        $called = [];
        foreach ($parts as $index => $part) {
            if (isset($this->parts[$index])) {
                array_push($chunks, ...$this->follow($index, $part));

                continue;
            }
            if ($part instanceof ToolMessagePart) {
                array_push($chunks, ...$this->call($part->toolCallId, $part->toolName, $part->input, $part->title));
                $called[$index] = $part;

                continue;
            }
            array_push($chunks, ...$this->settle($called));
            $called = [];
            if ($part instanceof TextMessagePart) {
                array_push($chunks, ...$this->text($part->text), ...($part->state === TextState::Done ? $this->closeText() : []));
            } else {
                array_push($chunks, ...$this->stepStart());
            }
        }

        return [...$chunks, ...$this->settle($called)];
    }

    /** @return list<MessageChunk> */
    public function stepStart(): array
    {
        $chunks = [...$this->stepEnd(), new StartStepChunk];
        $this->inStep = true;
        $this->parts[] = new StepStartMessagePart;

        return $chunks;
    }

    /** @return list<MessageChunk> */
    public function text(string $delta): array
    {
        $chunks = [];
        if ($this->openText() === null) {
            $this->parts[] = new TextMessagePart('', TextState::Streaming);
            $chunks[] = new TextStartChunk($this->textId(count($this->parts) - 1));
        }

        return $delta === '' ? $chunks : [...$chunks, $this->write(count($this->parts) - 1, $delta)];
    }

    /**
     * @param  Map<mixed>  $input
     * @return list<MessageChunk>
     */
    public function call(string $id, string $tool, Map $input, string|Absent $title): array
    {
        $chunks = [...$this->closeText(), new ToolInputAvailableChunk($input, $id, $tool, $title)];
        $this->parts[] = new ToolMessagePart($input, ToolCallState::InputAvailable, $id, $tool, title: $title);

        return $chunks;
    }

    /** @return list<MessageChunk> */
    public function propose(string $call, string $approval, Proposal $proposal): array
    {
        return $this->change($call, fn (ToolMessagePart $part): ToolMessagePart => self::with($part, ToolCallState::ApprovalRequested, new ToolApproval($approval, descriptor: $proposal)));
    }

    /** @return list<MessageChunk> */
    public function answer(string $approval, bool $approved, string|Absent $reason = Absent::Property): array
    {
        $asked = array_find($this->tools(), fn (ToolMessagePart $part): bool => $part->approval instanceof ToolApproval && $part->approval->id === $approval);

        return $asked === null ? [] : $this->change($asked->toolCallId, fn (ToolMessagePart $part): ToolMessagePart => self::with(
            $part,
            ToolCallState::ApprovalResponded,
            new ToolApproval($approval, $approved, $part->approval instanceof ToolApproval ? $part->approval->descriptor : Absent::Property, $reason),
        ));
    }

    /** @return list<MessageChunk> */
    public function output(string $call, ToolOutput $output): array
    {
        return $this->change($call, fn (ToolMessagePart $part): ToolMessagePart => self::with($part, ToolCallState::OutputAvailable, output: $output));
    }

    /** @return list<MessageChunk> */
    public function fail(string $call, string $error): array
    {
        return $this->change($call, fn (ToolMessagePart $part): ToolMessagePart => self::with($part, ToolCallState::OutputError, error: $error));
    }

    /** @return list<MessageChunk> */
    public function deny(string $call): array
    {
        return $this->change($call, fn (ToolMessagePart $part): ToolMessagePart => self::with($part, ToolCallState::OutputDenied));
    }

    /** @return list<MessageChunk> */
    public function stepEnd(): array
    {
        $chunks = $this->closeText();
        if ($this->inStep) {
            $this->inStep = false;
            $chunks[] = new FinishStepChunk;
        }

        return $chunks;
    }

    /**
     * How the stream closes, once the answer's row holds its end.
     *
     * @param  string|null  $error  Why it failed, in the user's words.
     * @return list<MessageChunk>
     */
    public function end(AnswerStatus $status, ConversationMessageMetadata $metadata, ?string $error = null): array
    {
        return [
            ...($status === AnswerStatus::Stopped || $status === AnswerStatus::Interrupted ? $this->closeText() : $this->stepEnd()),
            ...match ($status) {
                AnswerStatus::Failed => [new MessageMetadataChunk($metadata), ...($error === null ? [] : [new ErrorChunk($error)])],
                AnswerStatus::Stopped => [new AbortChunk(Catalog::current()->message('assistant.stopped_by_user'))],
                AnswerStatus::Interrupted => [new MessageMetadataChunk($metadata)],
                default => [],
            },
            new FinishChunk($metadata),
        ];
    }

    /** @return list<MessageChunk> */
    public function closeText(): array
    {
        $index = $this->openText();
        if ($index === null) {
            return [];
        }
        $this->put($index, new TextMessagePart($this->written($index), TextState::Done));

        return [new TextEndChunk($this->textId($index))];
    }

    /** @return list<ToolMessagePart> */
    public function tools(): array
    {
        return array_values(array_filter($this->parts, fn (ConversationPart $part): bool => $part instanceof ToolMessagePart));
    }

    /** @return list<MessageChunk> */
    private function follow(int $index, ConversationPart $new): array
    {
        $old = $this->parts[$index];
        if ($old instanceof TextMessagePart && $new instanceof TextMessagePart) {
            $delta = substr($new->text, strlen($old->text));

            return [
                ...($delta === '' ? [] : [$this->write($index, $delta)]),
                ...($new->state === TextState::Done && $old->state !== TextState::Done ? $this->closeText() : []),
            ];
        }

        return $old instanceof ToolMessagePart && $new instanceof ToolMessagePart && $old->state !== $new->state
            ? $this->settle([$index => $new])
            : [];
    }

    /**
     * @param  array<int, ToolMessagePart>  $called
     * @return list<MessageChunk>
     */
    private function settle(array $called): array
    {
        $chunks = [];
        foreach ($called as $index => $new) {
            $old = $this->parts[$index];
            if ($old instanceof ToolMessagePart) {
                array_push($chunks, ...self::passed($old, $new));
                $this->put($index, $new);
            }
        }

        return $chunks;
    }

    /**
     * @param  Closure(ToolMessagePart): ToolMessagePart  $change
     * @return list<MessageChunk>
     */
    private function change(string $call, Closure $change): array
    {
        foreach ($this->parts as $index => $part) {
            if ($part instanceof ToolMessagePart && $part->toolCallId === $call) {
                return $this->settle([$index => $change($part)]);
            }
        }

        return [];
    }

    private static function with(ToolMessagePart $part, ToolCallState $state, ?ToolApproval $approval = null, ToolOutput|Absent $output = Absent::Property, string|Absent $error = Absent::Property): ToolMessagePart
    {
        return new ToolMessagePart($part->input, $state, $part->toolCallId, $part->toolName, $approval ?? $part->approval, $error, $output, $part->title);
    }

    /**
     * The chunks that take a call from one state to a later one, each stage once.
     *
     * @return list<MessageChunk>
     */
    private static function passed(ToolMessagePart $old, ToolMessagePart $new): array
    {
        $from = self::stage($old);
        $chunks = [];
        if ($new->approval instanceof ToolApproval) {
            if ($from < 1 && $new->approval->descriptor instanceof Proposal) {
                $chunks[] = new ToolApprovalRequestChunk($new->approval->descriptor, $new->approval->id, $new->toolCallId);
            }
            if ($from < 2 && $new->approval->approved !== Absent::Property) {
                $chunks[] = new ToolApprovalResponseChunk($new->approval->id, $new->approval->approved, $new->approval->reason);
            }
        }
        if ($from < 3) {
            array_push($chunks, ...match (true) {
                $new->state === ToolCallState::OutputAvailable && $new->output instanceof ToolOutput => [new ToolOutputAvailableChunk($new->output, $new->toolCallId)],
                $new->state === ToolCallState::OutputError => [new ToolOutputErrorChunk(is_string($new->errorText) ? $new->errorText : '', $new->toolCallId)],
                $new->state === ToolCallState::OutputDenied => [new ToolOutputDeniedChunk($new->toolCallId)],
                default => [],
            });
        }

        return $chunks;
    }

    private static function stage(ToolMessagePart $part): int
    {
        return match ($part->state) {
            ToolCallState::InputAvailable => 0,
            ToolCallState::ApprovalRequested => 1,
            ToolCallState::ApprovalResponded => 2,
            ToolCallState::OutputAvailable, ToolCallState::OutputError, ToolCallState::OutputDenied => 3,
        };
    }

    private function openText(): ?int
    {
        $last = count($this->parts) - 1;
        $part = $this->parts[$last] ?? null;

        return $part instanceof TextMessagePart && $part->state !== TextState::Done ? $last : null;
    }

    private function write(int $index, string $delta): TextDeltaChunk
    {
        $this->put($index, new TextMessagePart($this->written($index).$delta, TextState::Streaming));

        return new TextDeltaChunk($delta, $this->textId($index));
    }

    private function written(int $index): string
    {
        $part = $this->parts[$index];

        return $part instanceof TextMessagePart ? $part->text : '';
    }

    private function put(int $index, ConversationPart $part): void
    {
        $this->parts = array_values(array_replace($this->parts, [$index => $part]));
    }

    // A text's ID is its rank among the answer's texts, which a replay gives again.
    private function textId(int $index): string
    {
        return 'text-'.count(array_filter(array_slice($this->parts, 0, $index + 1), fn (ConversationPart $part): bool => $part instanceof TextMessagePart));
    }
}
