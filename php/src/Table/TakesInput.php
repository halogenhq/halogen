<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Schema\FilterIndicator;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/**
 * What a filter does with the input that its fields fill.
 *
 * @internal
 *
 * @template TInput of Input
 */
trait TakesInput
{
    /** @var class-string<TInput> */
    private string $input;

    private ?Closure $query = null;

    /** @var (Closure(TInput, Columns<TInput>): list<Indicator>)|null */
    private ?Closure $indicators = null;

    /**
     * @param  array<mixed>  $value
     * @return TInput|null
     */
    abstract private function input(array $value): ?Input;

    /**
     * @internal
     *
     * @return class-string<TInput>
     */
    public function inputClass(): string
    {
        return $this->input;
    }

    /**
     * Keeps the records that match the conditions which the closure adds for the input.
     *
     * @template TModel of Model
     *
     * @param  Closure(Builder<TModel>, TInput): mixed  $query
     * @return self<TInput>
     */
    public function queryUsing(Closure $query): self
    {
        $this->query = $query;

        return $this;
    }

    /**
     * The chips that say above the list what the filter keeps, in place of its label.
     *
     * @param  Closure(TInput, Columns<TInput>): list<Indicator>  $indicators
     * @return self<TInput>
     */
    public function indicatorsUsing(Closure $indicators): self
    {
        $this->indicators = $indicators;

        return $this;
    }

    /** @internal */
    public function apply(Builder $query, array $value, Closure $reach): void
    {
        $input = $this->input($value);
        if ($input !== null) {
            $query->where(fn (Builder $query): mixed => $this->query === null ? null : ($this->query)($query, $input));
        }
    }

    /** @internal */
    public function indicators(array $value): ?array
    {
        if ($this->indicators === null) {
            return null;
        }
        $input = $this->input($value);

        return $input === null ? null : array_map(fn (Indicator $indicator): FilterIndicator => $indicator->toSchema(), ($this->indicators)($input, new Columns($this->input)));
    }
}
