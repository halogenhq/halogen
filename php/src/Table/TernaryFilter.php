<?php

declare(strict_types=1);

namespace Halogen\Table;

use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Schema\Absent;
use Halogen\Schema\TernaryFilter as Schema;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;

final class TernaryFilter extends ValueFilter
{
    private bool $isNullable = false;

    private ?string $placeholder = null;

    private ?string $trueLabel = null;

    private ?string $falseLabel = null;

    private ?bool $default = null;

    private ?Closure $query = null;

    /** @param ModelColumn<Model, bool> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Yes keeps the records whose column holds a value, and no those whose column holds none.
     *
     * @param  ModelColumn<Model, mixed>  $column
     */
    public static function nullable(ModelColumn $column): self
    {
        $filter = new self($column);
        $filter->isNullable = true;

        return $filter;
    }

    /** Keeps the records of a query of the host's own for yes and for no. Give it `queryUsing()`. */
    public static function query(string $name): self
    {
        return new self(null, $name);
    }

    /**
     * Keeps the records that match the conditions which the closure adds for yes, or for no.
     *
     * @template TModel of Model
     *
     * @param  Closure(Builder<TModel>, bool): mixed  $query
     */
    public function queryUsing(Closure $query): self
    {
        $this->query = $query;

        return $this;
    }

    /** The text of the choice that keeps every record. */
    public function placeholder(string $placeholder): self
    {
        $this->placeholder = $placeholder;

        return $this;
    }

    public function trueLabel(string $label): self
    {
        $this->trueLabel = $label;

        return $this;
    }

    public function falseLabel(string $label): self
    {
        $this->falseLabel = $label;

        return $this;
    }

    public function default(bool $value): self
    {
        $this->default = $value;

        return $this;
    }

    public function accepts(): array
    {
        return $this->isNullable ? ValueKind::cases() : [ValueKind::Boolean];
    }

    /** @internal */
    public function toSchema(): Schema
    {
        return new Schema(
            $this->base(),
            default: $this->initial() ?? Absent::Property,
            falseLabel: $this->falseLabel ?? Absent::Property,
            placeholder: $this->placeholder ?? Absent::Property,
            trueLabel: $this->trueLabel ?? Absent::Property,
        );
    }

    /**
     * @internal
     *
     * @return '0'|'1'|null
     */
    public function read(string|array $asked): ?string
    {
        return match ($asked) {
            '1', 'true' => '1',
            '0', 'false' => '0',
            default => null,
        };
    }

    /**
     * @internal
     *
     * @return '0'|'1'|null
     */
    public function initial(): ?string
    {
        return $this->default === null ? null : ($this->default ? '1' : '0');
    }

    /** @internal */
    public function apply(Builder $query, string|array $value): void
    {
        if ($this->column === null) {
            $query->where(fn (Builder $query) => $this->query === null ? null : ($this->query)($query, $value === '1'));

            return;
        }
        $column = $query->qualifyColumn($this->column->name());
        if ($this->isNullable) {
            $query->whereNull($column, not: $value === '1');
        } else {
            $query->where($column, $value === '1');
        }
    }

    /** @internal */
    public function problems(): array
    {
        return array_keys(array_filter([
            'has no query to keep: call queryUsing()' => $this->column === null && $this->query === null,
            'keeps a column, so its queryUsing() never runs. Make it with query()' => $this->column !== null && $this->query !== null,
        ]));
    }
}
