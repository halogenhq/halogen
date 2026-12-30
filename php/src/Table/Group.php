<?php

declare(strict_types=1);

namespace Halogen\Table;

use BackedEnum;
use Closure;
use DateTimeInterface;
use DateTimeZone;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\Moments;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Trash;
use Halogen\Eloquent\ValueKind;
use Halogen\I18n\Timezone;
use Halogen\I18n\Translations;
use Halogen\I18n\Words;
use Halogen\Schema\Absent;
use Halogen\Schema\SortLevel;
use Halogen\Schema\TableGroup;
use Halogen\Support\EnumLabels;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Support\Facades\Date;

/** Keeps the records with one value together, under a row that names it. */
final class Group
{
    private string $label;

    private bool $isCollapsible = false;

    private bool $isCollapsed = false;

    private bool $isDescending = false;

    /**
     * @param  ModelColumn<Model, mixed>|RelatedColumn<*, mixed>  $column
     * @param  array<string>|null  $labels
     */
    private function __construct(
        /** @internal */
        public readonly ModelColumn|RelatedColumn $column,
        private ?array $labels = null,
        private readonly bool $isOfDays = false,
        private readonly bool $isOfEnum = false,
    ) {
        $this->label = Words::column($column instanceof RelatedColumn ? $column->relation() : $column->name());
    }

    /** @param ModelColumn<Model, mixed> $column */
    public static function make(ModelColumn $column): self
    {
        return new self($column);
    }

    /**
     * Groups by the cases of the enum that the model casts the column to, in their order.
     *
     * @param  ModelColumn<Model, BackedEnum>  $column
     */
    public static function enum(ModelColumn $column): self
    {
        return new self($column, EnumLabels::ofColumn($column), isOfEnum: true);
    }

    /**
     * Groups by the day that the column's moment falls on in the user's time zone.
     *
     * @param  ModelColumn<Model, DateTimeInterface>  $column
     */
    public static function date(ModelColumn $column): self
    {
        return new self($column, isOfDays: true);
    }

    /**
     * Groups by the related record, in the order of its title.
     *
     * @param  RelatedColumn<BelongsTo<covariant Model, covariant Model>, string>  $title
     */
    public static function relationship(RelatedColumn $title): self
    {
        return new self($title);
    }

    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /**
     * Titles the groups by their value, and orders them as the labels are. The values without one follow.
     *
     * @param  array<string>  $labels
     */
    public function labels(array $labels): self
    {
        $this->labels = $labels;

        return $this;
    }

    public function collapsible(): self
    {
        $this->isCollapsible = true;

        return $this;
    }

    /** Starts each group collapsed. */
    public function collapsed(): self
    {
        $this->isCollapsible = $this->isCollapsed = true;

        return $this;
    }

    /** Opens on the highest value first, as the newest day. */
    public function descending(): self
    {
        $this->isDescending = true;

        return $this;
    }

    /** @internal What the query string names the group. */
    public function name(): string
    {
        return $this->column instanceof RelatedColumn ? "{$this->column->relation()}__{$this->column->name()}" : $this->column->name();
    }

    /** @internal */
    public function level(): SortLevel
    {
        return new SortLevel($this->isDescending, $this->name());
    }

    /** @internal */
    public function toSchema(): TableGroup
    {
        return new TableGroup(
            $this->label,
            $this->name(),
            collapsed: $this->isCollapsed ?: Absent::Property,
            collapsible: $this->isCollapsible ?: Absent::Property,
            date: $this->isOfDays ?: Absent::Property,
            descending: $this->isDescending ?: Absent::Property,
        );
    }

    /**
     * The values that have a label, in their order.
     *
     * @internal
     *
     * @return list<string>|null
     */
    public function values(): ?array
    {
        return $this->labels === null ? null : array_map(strval(...), array_keys($this->labels));
    }

    /**
     * The group that the record is of, or null for the one of the records without a value.
     *
     * @internal
     */
    public function keyOf(Model $record): ?string
    {
        if ($this->column instanceof RelatedColumn) {
            // One that the user can't reach reads as none.
            $related = $record->getRelation($this->column->relation());
            $value = $related instanceof Model ? $related->getAttribute($this->column->belongsTo()->getOwnerKeyName()) : null;
        } else {
            $value = $record->getAttribute($this->column->name());
        }

        return match (true) {
            $value instanceof BackedEnum => (string) $value->value,
            $value instanceof DateTimeInterface => $this->day($value),
            is_bool($value) => $value ? 'true' : 'false',
            is_scalar($value) => (string) $value,
            default => null,
        };
    }

    /** @internal The model's own column that holds what the group is of. */
    public function columnName(): string
    {
        return $this->column instanceof RelatedColumn ? $this->column->belongsTo()->getForeignKeyName() : $this->column->name();
    }

    /** @internal The group of a value as the database gives it. */
    public function keyOfRaw(Model $model, mixed $value): ?string
    {
        return $this->column instanceof RelatedColumn ? (is_scalar($value) ? (string) $value : null) : $this->keyOf($model->newInstance()->setRawAttributes([$this->column->name() => $value]));
    }

    /** @internal The value that the database compares for a group's key. */
    public function valueOf(string $key): string|bool
    {
        return $this->column instanceof ModelColumn && ValueKind::ofCast((string) $this->column->cast()) === ValueKind::Boolean ? $key === 'true' : $key;
    }

    /** @internal */
    public function titleOf(Model $record, ?string $key): ?string
    {
        if ($key === null || ! $this->column instanceof RelatedColumn) {
            return $key === null ? null : $this->labels[$key] ?? $key;
        }
        $related = $record->getRelation($this->column->relation());
        $name = $this->column->name();
        $translations = Translations::current();
        $title = $related instanceof Model && $translations->translates($related, $name) ? $translations->text($related, $name)?->value : data_get($related, $name);

        return is_scalar($title) ? (string) $title : null;
    }

    /**
     * Keeps the records of one group.
     *
     * @internal
     *
     * @param  Builder<Model>  $query
     * @param  Closure(Builder<Model>): mixed  $reach  Keeps the related records that the user reaches.
     */
    public function keep(Builder $query, ?string $key, Closure $reach): void
    {
        if ($this->column instanceof RelatedColumn) {
            $relation = $this->column->belongsTo();
            $key === null ? $query->whereDoesntHave(Trash::relation($query, $this->column->relation()), fn (Builder $related): mixed => $reach($related)) : $query->where($query->qualifyColumn($relation->getForeignKeyName()), $key);

            return;
        }
        $name = $query->qualifyColumn($this->column->name());
        if ($key === null) {
            $query->whereNull($name);
        } elseif ($this->isOfDays) {
            $start = Date::parse($key, $this->isOfDates() ? null : Timezone::current());
            Moments::keep($query, $this->column, $start, $start->copy()->addDay());
        } else {
            $query->where($name, $this->valueOf($key));
        }
    }

    /**
     * @internal
     *
     * @return list<string>
     */
    public function problems(): array
    {
        return array_keys(array_filter([
            'needs a column that the model casts to a backed enum' => $this->isOfEnum && $this->labels === null,
            'has labels() of values, which a day has none of' => $this->isOfDays && $this->labels !== null,
            'has the values of a date, whose days are what group: use Group::date()' => ! $this->isOfDays && $this->column instanceof ModelColumn && ValueKind::ofCast((string) $this->column->cast()) === ValueKind::Date,
            'has labels() of values, and a related record is titled by its column' => $this->column instanceof RelatedColumn && $this->labels !== null,
        ]));
    }

    /** @internal */
    public function isOfDays(): bool
    {
        return $this->isOfDays;
    }

    private function isOfDates(): bool
    {
        return $this->column instanceof ModelColumn && ModelCast::isDay($this->column->cast());
    }

    private function day(DateTimeInterface $at): string
    {
        return $this->isOfDates() ? $at->format('Y-m-d') : Date::instance($at)->setTimezone(new DateTimeZone(Timezone::current()))->format('Y-m-d');
    }
}
