<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Closure;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Dialect;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Sql;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\Catalog;
use Halogen\Http\ListTable;
use Halogen\Support\EnumLabels;
use Halogen\Support\Name;
use Halogen\Table\Collation;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use InvalidArgumentException;

/**
 * A figure of a query's rows by the record that each belongs to, or by the value that each holds.
 *
 * @template TModel of Model
 */
final class Partition
{
    private const int MAX_GROUPS = 50;

    /** @var array<int|string, string>|null */
    private ?array $options = null;

    /** @var (Closure(string): ?ListUrl<*>)|null */
    private ?Closure $url = null;

    /**
     * @param  Builder<TModel>  $query
     * @param  Column<TModel, mixed>|RelatedColumn<*, mixed>  $by
     */
    private function __construct(private readonly Builder $query, private readonly Column|RelatedColumn $by) {}

    /**
     * @template TOf of Model
     *
     * @param  Builder<TOf>  $query
     * @param  Column<TOf, mixed>|RelatedColumn<BelongsTo<*, *>, mixed>  $by  A column whose cast or `options()` name its values, or what names the related record.
     * @return self<TOf>
     */
    public static function by(Builder $query, Column|RelatedColumn $by): self
    {
        return new self($query, $by);
    }

    /**
     * The groups in order, each by the value that it holds. A column that casts to an enum or to a boolean has its own.
     *
     * @param  array<int|string, string>  $options  The label of each value.
     * @return $this
     */
    public function options(array $options): self
    {
        $this->options = $options;

        return $this;
    }

    /**
     * Links each value to the records of its group, in a list that the user may see. The callback takes the group's value
     * as a filter does: an option's, `true` or `false`, or the key of the related record. "Other" leads nowhere.
     *
     * @param  Closure(string): ?ListUrl<*>  $url
     * @return $this
     */
    public function urlUsing(Closure $url): self
    {
        $this->url = $url;

        return $this;
    }

    /** @return list<PartitionValue> */
    public function count(): array
    {
        return $this->values(new Calculation(Figure::Count));
    }

    /**
     * @param  Column<TModel, int|float|numeric-string>  $column
     * @return list<PartitionValue>
     */
    public function sum(Column $column): array
    {
        return $this->values(new Calculation(Figure::Sum, $column));
    }

    /**
     * @param  Column<TModel, int|float|numeric-string>  $column
     * @return list<PartitionValue>
     */
    public function avg(Column $column): array
    {
        return $this->values(new Calculation(Figure::Average, $column));
    }

    /**
     * @param  Column<TModel, int|float|numeric-string>  $column
     * @return list<PartitionValue>
     */
    public function min(Column $column): array
    {
        return $this->values(new Calculation(Figure::Min, $column));
    }

    /**
     * @param  Column<TModel, int|float|numeric-string>  $column
     * @return list<PartitionValue>
     */
    public function max(Column $column): array
    {
        return $this->values(new Calculation(Figure::Max, $column));
    }

    /**
     * @internal
     *
     * @return list<PartitionValue>
     */
    public function values(Calculation $calculation): array
    {
        return $this->by instanceof RelatedColumn ? $this->ofRelated($calculation, $this->by) : $this->ofValues($calculation, $this->by);
    }

    /**
     * By the label, without the rows that relate no record.
     *
     * @param  RelatedColumn<*, mixed>  $label
     * @return list<PartitionValue>
     */
    private function ofRelated(Calculation $calculation, RelatedColumn $label): array
    {
        $relation = $this->query->getRelation($label->relation());

        if (! $relation instanceof BelongsTo) {
            throw new InvalidArgumentException("A partition groups its rows by a record that each belongs to, and {$label->model()}::{$label->relation()}() is no BelongsTo: group by a column, or by a BelongsTo.");
        }

        // The conditions of the relation come along, such as `withTrashed()`.
        $related = $relation->getRelated()->newQuery()->mergeConstraintsFrom($relation->getQuery());
        $labels = ListTable::inLanguages([$label]);
        $names = array_map(fn (int $at): string => "halogen_label_{$at}", array_keys($labels));
        $rows = $calculation->rows($this->query, ['halogen_key' => $relation->getForeignKeyName()])
            ->joinSub(
                $related->select([$relation->getQualifiedOwnerKeyName().' as halogen_owner', ...array_map(fn (Column|RelatedColumn $one, string $name): Sql => new Sql(Dialect::comparable($related, $one->name())." as {$name}"), $labels, $names)])->toBase(),
                'halogen_related',
                'halogen_related.halogen_owner',
                '=',
                'halogen_rows.halogen_key',
            )
            ->select(['halogen_owner', ...$names])->selectRaw($calculation->sql())
            ->groupBy('halogen_owner', ...$names);
        if ($labels === [$label]) {
            $rows->orderBy($names[0]);
        } else {
            $rows->orderBy(new Sql("case when {$names[0]} is null then 1 else 0 end"))->orderBy(new Sql(Dialect::collated($related, $names[0], Collation::CaseInsensitive)));
        }
        $values = [];

        foreach ($rows->orderBy('halogen_owner')->get() as $row) {
            $text = array_find(array_map(fn (string $name): mixed => $row->{$name} ?? null, $names), fn (mixed $text): bool => is_scalar($text) && trim((string) $text) !== '');
            $owner = $row->halogen_owner ?? null;
            $values[] = $this->value(is_scalar($text) ? (string) $text : '', $calculation->combine([Calculation::part($row)]), is_scalar($owner) ? (string) $owner : null);
        }

        return $values;
    }

    /**
     * @param  Column<TModel, mixed>  $column
     * @return list<PartitionValue>
     */
    private function ofValues(Calculation $calculation, Column $column): array
    {
        $isBoolean = ValueKind::ofCast((string) $column->cast()) === ValueKind::Boolean;
        $labels = array_slice($this->labels($column, $isBoolean), 0, self::MAX_GROUPS - 1, true);
        $parts = $others = [];
        $rows = $calculation->rows($this->query, ['halogen_key' => $column->name()])->select('halogen_key')->selectRaw($calculation->sql())->groupBy('halogen_key');

        foreach ($rows->get() as $row) {
            $key = $row->halogen_key ?? null;
            $key = $isBoolean && $key !== null ? (int) filter_var($key, FILTER_VALIDATE_BOOL) : $key;

            if ((is_int($key) || is_string($key)) && isset($labels[$key])) {
                $parts[$key][] = Calculation::part($row);
            } else {
                $others[] = Calculation::part($row);
            }
        }

        $values = array_map(fn (string $label, int|string $key): PartitionValue => $this->value($label, $calculation->combine($parts[$key] ?? []), $isBoolean ? var_export((bool) $key, true) : (string) $key), $labels, array_keys($labels));
        $other = $this->value(Catalog::current()->message('widgets.chart.other'), $calculation->combine($others));

        return $other->value == 0 ? $values : [...$values, $other];
    }

    /**
     * @param  Column<TModel, mixed>  $column
     * @return array<int|string, string>
     */
    private function labels(Column $column, bool $isBoolean): array
    {
        if ($this->options !== null) {
            return $this->options;
        }

        if ($isBoolean) {
            return [1 => Catalog::current()->message('values.true'), 0 => Catalog::current()->message('values.false')];
        }

        $enum = ModelCast::enum($column->cast()) ?? throw new InvalidArgumentException("A partition by [{$column->name()}] names a group for each of its values: give it `options()`, or cast the column to an enum.");

        return EnumLabels::of($enum::cases());
    }

    // A group of no value of its own has no list.
    private function value(string $label, int|float|string|null $value, ?string $of = null): PartitionValue
    {
        return new PartitionValue($label, is_string($value) ? (float) $value : $value ?? 0, $this->url === null || $of === null ? null : ($this->url)($of));
    }
}
