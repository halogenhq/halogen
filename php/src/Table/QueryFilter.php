<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Schema\Absent;
use Halogen\Schema\QueryFilter as Schema;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

/** Keeps the records of a query of the host's own while it is on. */
final class QueryFilter extends ValueFilter
{
    private bool $isToggle = false;

    private bool $isOn = false;

    private ?Closure $query = null;

    public static function make(string $name): self
    {
        return new self(null, $name);
    }

    /**
     * Keeps the records that match the conditions which the closure adds.
     *
     * @template TModel of Model
     *
     * @param  Closure(Builder<TModel>): mixed  $query
     */
    public function queryUsing(Closure $query): self
    {
        $this->query = $query;

        return $this;
    }

    /** Shows a toggle in place of a checkbox. */
    public function toggle(): self
    {
        $this->isToggle = true;

        return $this;
    }

    /** Turns the filter on while the query string sets no filter. */
    public function default(): self
    {
        $this->isOn = true;

        return $this;
    }

    public function accepts(): array
    {
        return [];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema($this->base(), default: $this->initial() ?? Absent::Property, toggle: $this->isToggle ?: Absent::Property);
    }

    /**
     * @internal
     *
     * @return '1'|null
     */
    public function read(string|array $asked): ?string
    {
        return in_array($asked, ['1', 'true'], true) ? '1' : null;
    }

    /**
     * @internal
     *
     * @return '1'|null
     */
    public function initial(): ?string
    {
        return $this->isOn ? '1' : null;
    }

    /** @internal */
    public function apply(Builder $query, string|array $value): void
    {
        if ($this->query !== null) {
            $query->where($this->query);
        }
    }

    /** @internal */
    public function problems(): array
    {
        return $this->query === null ? ['has no query to keep: call queryUsing()'] : [];
    }
}
