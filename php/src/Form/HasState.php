<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Schema\Absent;
use Halogen\Schema\LiveField;
use Illuminate\Database\Eloquent\Model;

/**
 * How a value changes between the record and the form, and what a change of it does to the others.
 *
 * @internal
 */
trait HasState
{
    /** @var (Closure(FormState): mixed)|null */
    public private(set) ?Closure $afterStateUpdated = null;

    private ?LiveField $live = null;

    /** @var list<Closure> */
    private array $formats = [];

    /** @var list<Closure> */
    private array $dehydrates = [];

    /** @var list<Closure> */
    private array $mutates = [];

    /**
     * Changes what the pages show of the record's value, such as cents into a price. It gets the value and the record.
     * Pair it with `dehydrateStateUsing()`, which turns the value back.
     *
     * @template TState
     * @template TRecord of Model
     *
     * @param  Closure(TState, TRecord): mixed  $format
     */
    public function formatStateUsing(Closure $format): static
    {
        $this->formats[] = $format;

        return $this;
    }

    /**
     * Changes the value that the user typed, before the rules read it. A blank one stays blank.
     *
     * @template TState
     *
     * @param  Closure(TState): mixed  $dehydrate
     */
    public function dehydrateStateUsing(Closure $dehydrate): static
    {
        $this->dehydrates[] = $dehydrate;

        return $this;
    }

    /**
     * Changes the valid value before the record takes it. A blank one stays blank.
     *
     * @template TState
     *
     * @param  Closure(TState): mixed  $mutate
     */
    public function mutateDehydratedStateUsing(Closure $mutate): static
    {
        $this->mutates[] = $mutate;

        return $this;
    }

    /**
     * Runs on the server each time the user changes the field, and writes nothing. It reads and sets the form's other
     * fields:
     *
     *     ->afterStateUpdated(fn (FormState $state) => $state->set($meetup->capacity, 40))
     *
     * A save still goes by the fields' own rules and conditions.
     *
     * @param  Closure(FormState): mixed  $hook
     */
    public function afterStateUpdated(Closure $hook): static
    {
        $this->afterStateUpdated = $hook;

        return $this;
    }

    /** Runs `afterStateUpdated()` once the user leaves the field, rather than as the value changes. */
    public function liveOnBlur(): static
    {
        $this->live = new LiveField(onBlur: true);

        return $this;
    }

    /** Runs `afterStateUpdated()` once the value has stopped changing for so long. */
    public function liveDebounced(int $milliseconds): static
    {
        $this->live = new LiveField(debounce: $milliseconds);

        return $this;
    }

    /**
     * The record's value as the form shows it.
     *
     * @internal
     */
    public function fill(mixed $value, Model $record): mixed
    {
        return array_reduce($this->formats, fn (mixed $state, Closure $format): mixed => $format($state, $record), $this->hydrate($value, $record));
    }

    /**
     * The browser's value as the rules and the conditions read it.
     *
     * @internal
     */
    public function receive(mixed $value): mixed
    {
        $state = $this->clean($value);

        // A value of another kind than the field's fails its rules.
        return self::isEmpty($state) || ! $this->isScalar($state)
            ? $state
            : array_reduce($this->dehydrates, fn (mixed $state, Closure $dehydrate): mixed => $dehydrate($state), $state);
    }

    /**
     * The valid value as the model takes it.
     *
     * @internal
     */
    public function store(mixed $value): mixed
    {
        return array_reduce($this->mutates, fn (mixed $state, Closure $mutate): mixed => $mutate($state), $this->dehydrate($value));
    }

    /**
     * The valid value as the model takes it, and what a blank one writes.
     *
     * @internal
     */
    public function storeOrBlank(mixed $value): mixed
    {
        return $this->isLeftBlank($value) ? $this->blank() : $this->store($value);
    }

    /** @internal Laravel's validator runs no rule on a text of spaces alone. */
    public function isLeftBlank(mixed $value): bool
    {
        return $value === null || is_string($value) && trim($value) === '';
    }

    protected function isScalar(mixed $value): bool
    {
        return is_scalar($value);
    }

    private function liveField(): LiveField|Absent
    {
        return $this->afterStateUpdated === null ? Absent::Property : $this->live ?? new LiveField;
    }
}
