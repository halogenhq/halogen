<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Schema\Absent;
use Halogen\Schema\SharedContextLabel;
use Halogen\Schema\UndoneRun;
use Laravel\Ai\Messages\Message;

/**
 * What a message's row keeps for the provider and the run. The browser never reads it.
 *
 * @internal
 */
final class Steps
{
    /** @var list<Turn> */
    public array $turns = [];

    /** @var list<CallResult> Those of the step that runs or waits, until the last of its calls has one. */
    public array $results = [];

    /** @var list<FrozenCall> */
    public array $proposals = [];

    /** @var list<array<string, mixed>> What the user's message shares, as the browser sent it. */
    public array $shared = [];

    /** @var list<SharedContextLabel> */
    public array $labels = [];

    /** Why the run failed, in the user's words. */
    public ?string $error = null;

    public int $steps = 0;

    public int $calls = 0;

    /** Whether a later answer emptied the results. */
    public bool $isEmptied = false;

    /** @var array<string, string> The provider's own ID of each call, by the panel's. */
    public array $providerIds = [];

    /** @var array<string, UndoneRun> What the user's undos did with the calls of the answer to this message. */
    public array $undone = [];

    /** @var list<string> The undone calls that this message told the model of. */
    public array $told = [];

    public static function read(mixed $stored): self
    {
        $stored = Fields::of($stored);
        $steps = new self;
        $steps->turns = array_map(Turn::read(...), $stored->each('turns'));
        $steps->results = array_map(CallResult::read(...), $stored->each('results'));
        $steps->proposals = array_map(FrozenCall::read(...), $stored->each('proposals'));
        $steps->shared = array_map(fn (Fields $shared): array => $shared->map('of'), $stored->each('shared'));
        $steps->labels = array_map(fn (Fields $label): SharedContextLabel => new SharedContextLabel($label->text('label'), $label->textOr('url') ?? Absent::Property), $stored->each('labels'));
        $steps->error = $stored->textOr('error');
        $steps->steps = $stored->number('steps');
        $steps->calls = $stored->number('calls');
        $steps->isEmptied = $stored->flag('emptied');
        $steps->providerIds = array_filter($stored->map('providerIds'), is_string(...));
        $steps->undone = array_map(function (mixed $undone): UndoneRun {
            $undone = Fields::of($undone);

            return new UndoneRun($undone->number('kept'), $undone->number('refused'), $undone->number('restored'));
        }, $stored->map('undone'));
        $steps->told = $stored->texts('told');

        return $steps;
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return array_filter([
            'turns' => array_map(fn (Turn $turn): array => $turn->toArray(), $this->turns),
            'results' => array_map(fn (CallResult $result): array => $result->toArray(), $this->results),
            'proposals' => array_map(fn (FrozenCall $frozen): array => $frozen->toArray(), $this->proposals),
            'shared' => array_map(fn (array $shared): array => ['of' => $shared], $this->shared),
            'labels' => $this->labels,
            'error' => $this->error,
            'steps' => $this->steps,
            'calls' => $this->calls,
            'emptied' => $this->isEmptied,
            'providerIds' => $this->providerIds,
            'undone' => $this->undone,
            'told' => $this->told,
        ]);
    }

    /** @return list<CallResult> */
    public function allResults(): array
    {
        return array_merge($this->results, ...array_map(fn (Turn $turn): array => $turn->results, $this->turns));
    }

    /** @return list<FrozenCall> */
    public function waiting(): array
    {
        return array_values(array_filter($this->proposals, fn (FrozenCall $frozen): bool => $frozen->approved === null));
    }

    public function answer(FrozenCall $answered): void
    {
        $this->proposals = array_map(fn (FrozenCall $frozen): FrozenCall => $frozen->id === $answered->id ? $answered : $frozen, $this->proposals);
    }

    /** Gives the model the results of the last calls, in the order that it made them. */
    public function closeCalls(): void
    {
        $results = array_combine(array_map(fn (CallResult $result): string => $result->id, $this->results), $this->results);
        $calls = array_last(array_filter($this->turns, fn (Turn $turn): bool => $turn->calls !== []))->calls ?? [];
        $this->turns[] = Turn::ofResults(array_values(array_filter(array_map(fn (ToolTurn $call): ?CallResult => $results[$call->id] ?? null, $calls))));
        $this->results = [];
    }

    /** Empties the results of the calls, which a later answer reads again if it needs them. */
    public function empty(): void
    {
        $this->isEmptied = true;
        $this->turns = array_map(fn (Turn $turn): Turn => $turn->emptied(), $this->turns);
        $this->results = array_map(fn (CallResult $result): CallResult => $result->emptied(), $this->results);
    }

    /** Drops what the provider reads again within one run. */
    public function settle(): void
    {
        $this->turns = array_map(fn (Turn $turn): Turn => $turn->withoutReplay(), $this->turns);
    }

    /**
     * The conversation as a step sends it, from a message of the user's, with a result for each call that has none, as a
     * provider requires.
     *
     * @param  list<self>  $rows  Oldest first.
     * @return list<Message>
     */
    public static function history(array $rows): array
    {
        $messages = $open = $ids = [];
        foreach ($rows as $steps) {
            foreach ($steps->turns as $turn) {
                if ($messages === [] && $turn->role !== 'user') {
                    continue;
                }
                if ($open !== [] && $turn->role !== 'tool') {
                    $messages[] = Turn::ofResults($open)->toMessage($ids);
                }
                $messages[] = $turn->toMessage($steps->providerIds);
                $open = array_map(CallResult::unfinished(...), $turn->calls);
                $ids = $steps->providerIds;
            }
        }

        return $open === [] ? $messages : [...$messages, Turn::ofResults($open)->toMessage($ids)];
    }
}
