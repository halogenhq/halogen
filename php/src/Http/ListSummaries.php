<?php

declare(strict_types=1);

namespace Halogen\Http;

use Brick\Math\BigDecimal;
use Closure;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\Sql;
use Halogen\Schema\Absent;
use Halogen\Schema\ColumnSummary;
use Halogen\Schema\Map;
use Halogen\Schema\SummaryIcon;
use Halogen\Schema\SummaryKind;
use Halogen\Schema\SummaryRange;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Halogen\Table\Count;
use Halogen\Table\CustomSummary;
use Halogen\Table\Group;
use Halogen\Table\IconColumn;
use Halogen\Table\Summarizer;
use Halogen\Widgets\Calculation;
use Halogen\Widgets\Figure;
use Halogen\Widgets\Part;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Query\Builder as QueryBuilder;

/**
 * What the columns of a list come to, computed by the database in one row.
 *
 * @internal
 */
final readonly class ListSummaries
{
    // SQLite takes 500 selects in one union.
    private const int MOST_IN_UNION = 100;

    /** @param non-empty-list<Column> $columns Those that have summaries. */
    private function __construct(private array $columns, private RecordValues $values) {}

    public static function of(ListTable $table, RecordValues $values): ?self
    {
        $columns = array_values(array_filter($table->columns, fn (Column $column): bool => $column->summarizers !== []));

        return $columns === [] ? null : new self($columns, $values);
    }

    /**
     * @param  Builder<Model>  $records
     * @return Map<ColumnSummary>
     */
    public function over(Builder $records): Map
    {
        return $this->read($records->getModel(), $this->selected($records)->first());
    }

    /**
     * Over all the records of each group that a page shows.
     *
     * @param  Builder<Model>  $records
     * @param  list<string|null>  $keys
     * @param  Closure(Builder<Model>): mixed  $reach
     * @return list<Map<ColumnSummary>>
     */
    public function ofGroups(Builder $records, Group $group, array $keys, Closure $reach): array
    {
        $model = $records->getModel();
        $found = $rows = [];
        $values = $group->isOfDays() ? [] : array_values(array_filter($keys, is_string(...)));
        if ($values !== []) {
            $name = $group->columnName();
            $kept = (clone $records)->whereIn($records->qualifyColumn($name), array_map($group->valueOf(...), $values));
            foreach ($this->selected($kept, $name)->addSelect("halogen_rows.{$name} as halogen_group")->groupBy("halogen_rows.{$name}")->get() as $row) {
                $found[$group->keyOfRaw($model, $row->halogen_group ?? null)] = $row;
            }
        }

        // The records of a day or of none, and those of a text that the engine's own comparison put in one group with another.
        $left = array_filter($keys, fn (?string $key): bool => $key === null || ! isset($found[$key]));
        foreach (array_chunk($left, self::MOST_IN_UNION, true) as $chunk) {
            $selects = [];
            foreach ($chunk as $at => $key) {
                $kept = clone $records;
                $group->keep($kept, $key, $reach);
                $selects[] = $this->selected($kept)->selectRaw('? as halogen_group', [$at]);
            }
            $union = array_shift($selects);
            foreach ($selects as $one) {
                $union->unionAll($one);
            }
            foreach ($union->get() as $row) {
                $at = $row->halogen_group ?? null;
                $rows[is_numeric($at) ? (int) $at : -1] = $row;
            }
        }

        return array_map(fn (?string $key, int $at): Map => $this->read($model, $rows[$at] ?? $found[(string) $key] ?? null), $keys, array_keys($keys));
    }

    /**
     * Over rows that no query reads.
     *
     * @param  list<Model>  $rows
     * @return Map<ColumnSummary>
     */
    public function ofRows(array $rows): Map
    {
        $answers = [];
        foreach ($this->columns as $column) {
            $values = array_values(array_filter(array_map(fn (Model $row): mixed => $row->getAttributes()[$column->name()] ?? null, $rows), fn (mixed $value): bool => $value !== null));
            $count = count($values);
            foreach ($column->summarizers as $summarizer) {
                array_push($answers, ...match ($summarizer->kind()) {
                    SummaryKind::Count => [$count, ...array_map(fn (mixed $icon): int => count(array_filter($values, fn (mixed $value): bool => $value == $icon)), self::iconsOf($column, $summarizer))],
                    SummaryKind::Sum, SummaryKind::Average => [self::sum($values), $count],
                    SummaryKind::Range => $values === [] ? [null, null] : [min($values), max($values)],
                    SummaryKind::Custom => [null],
                });
            }
        }

        return $this->read($rows[0] ?? new NoRecord, (object) $answers);
    }

    /** @param list<mixed> $values */
    private static function sum(array $values): ?string
    {
        return $values === [] ? null : (string) array_reduce($values, fn (BigDecimal $sum, mixed $value): BigDecimal => $sum->plus(Part::read($value, 1)->amount ?? 0), BigDecimal::zero());
    }

    /**
     * @param  Builder<Model>  $records
     * @param  string|null  $beside  A column that the outer query reads too.
     */
    private function selected(Builder $records, ?string $beside = null): QueryBuilder
    {
        $hasCustom = array_any($this->columns, fn (Column $column): bool => array_any($column->summarizers, fn (Summarizer $one): bool => $one instanceof CustomSummary));
        $names = array_values(array_unique(array_filter([...array_map(fn (Column $column): string => $column->name(), $this->columns), $beside])));
        $rows = (clone $records)->select($hasCustom ? [$records->qualifyColumn('*')] : array_map($records->qualifyColumn(...), $names))->toBase()->reorder();
        $query = $records->getQuery()->newQuery()->fromSub($rows, 'halogen_rows');
        foreach ($this->parts($records->getModel()) as $at => [$sql, $bindings]) {
            $query->addSelect(new Sql("{$sql} as summary_{$at}"))->addBinding($bindings, 'select');
        }

        return $query;
    }

    /** @return list<array{string, list<mixed>}> */
    private function parts(Model $model): array
    {
        $grammar = $model->getConnection()->getQueryGrammar();
        $parts = [];
        foreach ($this->columns as $column) {
            $name = $grammar->wrap("halogen_rows.{$column->name()}");
            foreach ($column->summarizers as $summarizer) {
                array_push($parts, ...match ($summarizer->kind()) {
                    SummaryKind::Count => [["count({$name})", []], ...array_map(fn (mixed $value): array => ["count(case when {$name} = ? then 1 end)", [$value]], self::iconsOf($column, $summarizer))],
                    SummaryKind::Sum, SummaryKind::Average => [["sum({$name})", []], ["count({$name})", []]],
                    SummaryKind::Range => [["min({$name})", []], ["max({$name})", []]],
                    SummaryKind::Custom => [[$summarizer instanceof CustomSummary ? (string) $summarizer->aggregate->getValue($grammar) : 'null', []]],
                });
            }
        }

        return $parts;
    }

    /** @return Map<ColumnSummary> */
    private function read(Model $model, ?object $row): Map
    {
        $row = array_values((array) $row);
        $next = function () use (&$row): mixed {
            return array_shift($row);
        };
        $summaries = [];
        foreach ($this->columns as $column) {
            $source = $column->column;
            assert($source instanceof ModelColumn);
            $of = $custom = [];
            foreach ($column->summarizers as $summarizer) {
                if ($summarizer instanceof CustomSummary) {
                    $custom[$summarizer->key()] = $this->custom($model, $source, $next(), $summarizer->isPlain);

                    continue;
                }
                $of += match ($summarizer->kind()) {
                    SummaryKind::Count => ['count' => self::whole($next()), ...(($icons = self::iconsOf($column, $summarizer)) === [] ? [] : ['icons' => array_map(fn (mixed $value): SummaryIcon => new SummaryIcon(self::whole($next()), $value), $icons)])],
                    SummaryKind::Sum => ['sum' => (new Calculation(Figure::Sum, $source))->combine([Part::read($next(), $next())])],
                    SummaryKind::Average => ['average' => (new Calculation(Figure::Average, $source))->combine([Part::read($next(), $next())])],
                    SummaryKind::Range => ['range' => (function () use ($model, $source, $next): SummaryRange {
                        $least = $this->held($model, $source, $next());

                        return new SummaryRange($this->held($model, $source, $next()), $least);
                    })()],
                    SummaryKind::Custom => [],
                };
            }
            $summaries[$column->name()] = new ColumnSummary(...$of, custom: $custom === [] ? Absent::Property : new Map($custom));
        }

        return new Map($summaries);
    }

    /** @return list<mixed> The values whose records the count tells apart. */
    private static function iconsOf(Column $column, Summarizer $summarizer): array
    {
        return $column instanceof IconColumn && $summarizer instanceof Count && $summarizer->countsIcons ? $column->values() : [];
    }

    /** @param ModelColumn<Model, mixed> $column */
    private function custom(Model $model, ModelColumn $column, mixed $value, bool $isPlain): int|float|string|null
    {
        return match (true) {
            $value === null => null,
            $isPlain => is_scalar($value) ? (string) $value : null,
            is_int($value) => RecordKey::of($value),
            is_float($value) => $value,
            is_bool($value) => (int) $value,
            is_numeric($value) => preg_match('/^-?\d+$/', $value) === 1 ? RecordKey::of((int) $value) : (Calculation::isExact($column) ? $value : (float) $value),
            default => $this->held($model, $column, $value),
        };
    }

    /**
     * The value as the record that holds it carries it.
     *
     * @param  ModelColumn<Model, mixed>  $column
     */
    private function held(Model $model, ModelColumn $column, mixed $value): int|float|string|null
    {
        $record = $model->newInstance()->setRawAttributes([$column->name() => $value]);
        $held = $value === null ? null : ($this->values->attributes($record, [$column->name()])[$column->name()] ?? null);

        return is_int($held) || is_float($held) || is_string($held) ? $held : null;
    }

    private static function whole(mixed $count): int
    {
        return is_numeric($count) ? (int) $count : 0;
    }
}
