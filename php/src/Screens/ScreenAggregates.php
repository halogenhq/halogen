<?php

declare(strict_types=1);

namespace Halogen\Screens;

use BackedEnum;
use Closure;
use Halogen\Ai\ProgramOperation;
use Halogen\Ai\Tools\Arguments;
use Halogen\Ai\Tools\Reach;
use Halogen\Ai\Tools\Tool;
use Halogen\Assistant\Fields;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\ModelCast;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\Relation;
use Halogen\Eloquent\TableColumns;
use Halogen\Eloquent\ValueKind;
use Halogen\Http\Catalog;
use Halogen\Http\ListRecords;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Http\SourceResource;
use Halogen\PanelResources;
use Halogen\Records\Exposed;
use Halogen\Records\ProgramGate;
use Halogen\Records\ProgramRecords;
use Halogen\Schema\Absent;
use Halogen\Schema\Interval;
use Halogen\Schema\NumberFormat;
use Halogen\Schema\ScreenAggregate;
use Halogen\Schema\Stat as StatSchema;
use Halogen\Table\Column as TableColumn;
use Halogen\Table\SelectColumn;
use Halogen\Table\TextColumn;
use Halogen\Widgets\Calculation;
use Halogen\Widgets\Chart;
use Halogen\Widgets\Figure;
use Halogen\Widgets\Part;
use Halogen\Widgets\Partition;
use Halogen\Widgets\PartitionValue;
use Halogen\Widgets\Stat;
use Halogen\Widgets\Trend;
use Halogen\Widgets\TrendValue;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Support\Str;
use Throwable;

/**
 * The figures of a screen over what a list matches, by the names of the columns that it shows its viewer. A column is
 * refused before anything reads it, and each part is computed as its data is asked for.
 *
 * @internal
 */
final readonly class ScreenAggregates
{
    private const int DAYS = 30;

    // With "Other" after them, as many groups as a partition has.
    private const int GROUPS = 49;

    public function __construct(
        private Reach $reach,
        private ScreenLists $lists,
        private ProgramRecords $records,
        private ProgramGate $gate,
        private ListTables $tables,
        private PanelResources $resources,
    ) {}

    /**
     * @param  Fields  $stat  The contract's `ScreenStat`.
     * @return Closure(): StatSchema
     *
     * @throws Unreadable
     */
    public function stat(Fields $stat, string $path): Closure
    {
        $date = $stat->textOr('date');
        if ($date === null && isset($stat->values['days'])) {
            throw Unreadable::at("{$path}.days", '`days` compares the days of a `date`: name the date column.');
        }
        [$at, $table, $matching] = $this->matching($stat, $path);
        [$column, $dated] = self::all([
            fn (): ?Column => $this->numbers($at, $table, $stat, $path),
            fn (): ?Column => $date === null ? null : $this->date($at, $table, $date, $path),
        ]);
        $made = Stat::calculated($stat->text('label'), $matching, new Calculation(self::figure($stat), $column));
        if ($dated !== null) {
            $made->comparePrevious($dated, $stat->number('days') ?: self::DAYS);
        }

        return function () use ($made, $table, $column): StatSchema {
            $read = $made->toSchema();

            return new StatSchema($read->label, $read->value, comparison: $read->comparison, numeric: self::format($table, $column) ?? Absent::Property);
        };
    }

    /**
     * @param  Fields  $chart  The contract's `ScreenChart`.
     * @return Closure(): array{Chart, list<ShownFigure>}
     *
     * @throws Unreadable
     */
    public function chart(Fields $chart, string $path): Closure
    {
        [$date, $by, $interval] = [$chart->textOr('date'), $chart->textOr('by'), Interval::tryFrom($chart->text('interval'))];
        if (($date === null) === ($by === null)) {
            throw Unreadable::at($path, $date === null
                ? 'A chart needs a `date` to bucket the records by, or a column to group them `by`.'
                : 'A chart is over a `date` or `by` a column, not both.');
        }
        $missing = $date === null ? [] : array_diff_key([
            'interval' => new Fault("{$path}.interval", 'A chart over a date takes an `interval`: day, week, month or year.'),
            'last' => new Fault("{$path}.last", 'A chart over a date takes `last`: how many buckets it covers, up to today\'s.'),
        ], $chart->values);
        if ($missing !== []) {
            throw new Unreadable(array_values($missing));
        }
        [$at, $table, $matching] = $this->matching($chart, $path);
        $relation = $by === null ? null : $this->relation($at, $table, $by);
        [$column, $split] = self::all([
            fn (): ?Column => $this->numbers($at, $table, $chart, $path),
            fn (): ?Column => match (true) {
                $date !== null => $this->date($at, $table, $date, $path),
                $relation === null => $this->grouped($at, $table, (string) $by, $path),
                default => null,
            },
        ]);
        $calculation = new Calculation(self::figure($chart), $column);
        $format = self::format($table, $column);
        $label = $chart->textOr('heading') ?? $at->resource->pluralModelLabel();
        $drawn = match ($chart->text('chart')) {
            'line' => Chart::line(),
            'bar' => Chart::bar(),
            'area' => Chart::area(),
            default => Chart::pie(),
        };
        if ($format !== null) {
            $drawn->yAxis($format);
        }
        if ($split !== null && $interval !== null && $date !== null) {
            $trend = Trend::of($matching, $split)->per($interval)->last($chart->number('last'));

            return function () use ($trend, $calculation, $drawn, $label, $format): array {
                $values = $trend->values($calculation);

                return [$drawn->trend($label, $values), array_map(fn (TrendValue $value): ShownFigure => new ShownFigure($value->label(), $value->value, $format), $values)];
            };
        }
        $groups = $split === null && $relation !== null
            ? $this->byRelated($matching, $calculation, $relation, "{$path}.by")
            : fn (): array => $split === null ? [] : Partition::by($matching, $split)->values($calculation);

        return function () use ($groups, $drawn, $label, $format): array {
            $values = $groups();

            return [$drawn->partition($label, $values), array_map(fn (PartitionValue $value): ShownFigure => new ShownFigure($value->label, $value->value, $format), $values)];
        };
    }

    /**
     * @return array{Exposed, ListTable, Builder<Model>}
     *
     * @throws Unreadable
     */
    private function matching(Fields $part, string $path): array
    {
        [$at, $table, $query] = $this->lists->asked($part, $path);
        if ($at->resource instanceof SourceResource || $at->resource->recordStore() !== null) {
            throw Unreadable::at("{$path}.aggregate", 'These records can\'t be aggregated.');
        }

        return [$at, $table, ListRecords::matching($at->resource, ListRecords::listed($at->resource, $table, $query), $table, $query)];
    }

    private static function figure(Fields $part): Figure
    {
        return match (ScreenAggregate::from($part->text('aggregate'))) {
            ScreenAggregate::Count => Figure::Count,
            ScreenAggregate::Sum => Figure::Sum,
            ScreenAggregate::Avg => Figure::Average,
            ScreenAggregate::Min => Figure::Min,
            ScreenAggregate::Max => Figure::Max,
        };
    }

    /**
     * @template T
     *
     * @param  list<Closure(): T>  $reads
     * @return list<T>
     *
     * @throws Unreadable With the faults of them all.
     */
    private static function all(array $reads): array
    {
        $values = $faults = [];
        foreach ($reads as $read) {
            try {
                $values[] = $read();
            } catch (Unreadable $unreadable) {
                array_push($faults, ...$unreadable->faults);
            }
        }

        return $faults === [] ? $values : throw new Unreadable($faults);
    }

    /** @return Column<Model, mixed>|null */
    private function numbers(Exposed $at, ListTable $table, Fields $part, string $path): ?Column
    {
        [$aggregate, $name] = [$part->text('aggregate'), $part->textOr('column')];
        $isCount = self::figure($part) === Figure::Count;
        if ($isCount || $name === null) {
            return $isCount && $name === null ? null : throw Unreadable::at("{$path}.column", $isCount ? '`count` counts the records, and takes no column.' : "`{$aggregate}` takes a number column.");
        }
        $column = $this->seen($at, $table, $name, "{$path}.column");

        return self::kind($column) === ValueKind::Number ? $column : throw Unreadable::at("{$path}.column", "`{$name}` isn't a number column, which `{$aggregate}` takes.");
    }

    /** @return Column<Model, mixed> */
    private function date(Exposed $at, ListTable $table, string $name, string $path): Column
    {
        $column = $this->seen($at, $table, $name, "{$path}.date");

        return self::kind($column) === ValueKind::Date ? $column : throw Unreadable::at("{$path}.date", "`{$name}` isn't a date column.");
    }

    /** @return Column<Model, mixed> */
    private function grouped(Exposed $at, ListTable $table, string $name, string $path): Column
    {
        $column = $this->seen($at, $table, $name, "{$path}.by");

        return ValueKind::ofCast((string) $column->cast()) === ValueKind::Boolean || is_a((string) $column->cast(), BackedEnum::class, true)
            ? $column
            : throw Unreadable::at("{$path}.by", "`{$name}` has neither options nor `true` and `false`, and relates no record.");
    }

    /**
     * A column of the model that the viewer sees on every record. What a program reads of a record as another object says
     * nothing of its columns.
     *
     * @return Column<Model, mixed>
     */
    private function seen(Exposed $at, ListTable $table, string $name, string $path): Column
    {
        $seen = [];
        foreach ($at->representation() === null ? $table->columns : [] as $shown) {
            $column = $shown->column;
            if ($column instanceof Column && $this->tables->open($at->resource, [$column]) !== []) {
                $seen[$column->name()] = $column;
            }
        }

        return $seen[$name] ?? throw Unreadable::at($path, Unreadable::column($name, array_keys($seen)));
    }

    /** @param Column<Model, mixed> $column */
    private static function kind(Column $column): ?ValueKind
    {
        $cast = $column->cast();

        return match (true) {
            $cast === null => TableColumns::kind($column->holder(), $column->name()),
            // What the engine reads of an encrypted column is its cipher.
            Str::startsWith($cast, 'encrypted') => null,
            ModelCast::isDate($cast) => ValueKind::Date,
            default => ValueKind::ofCast($cast),
        };
    }

    /**
     * The relation to one record that `by` names, by itself or by its foreign key, where the list shows either.
     *
     * @return BelongsTo<Model, Model>|null
     */
    private function relation(Exposed $at, ListTable $table, string $by): ?BelongsTo
    {
        if ($at->representation() !== null) {
            return null;
        }
        $model = new ($at->resource->model());
        $shown = [];
        foreach ($table->columns as $column) {
            $source = $column->column;
            if (($source instanceof Column || $source instanceof RelatedColumn) && $this->tables->open($at->resource, [$source]) !== []) {
                $shown[] = $source instanceof RelatedColumn ? $source->relation() : $source->name();
                $shown[] = $column instanceof SelectColumn ? $column->relation() : null;
            }
        }
        $shown = array_values(array_filter($shown));
        $named = (new Columns($model::class))->{$by};
        foreach (array_unique([...($named instanceof Relation ? [$by] : []), ...$shown]) as $name) {
            $declared = (new Columns($model::class))->{$name};
            $relation = $declared instanceof Relation ? $model->{$name}() : null;
            if ($relation instanceof BelongsTo && ! $relation instanceof MorphTo && ($name === $by || $relation->getForeignKeyName() === $by) && array_intersect([$name, $relation->getForeignKeyName()], $shown) !== []) {
                return $relation;
            }
        }

        return null;
    }

    /**
     * Names the 49 groups of the most by the related records that the viewer may read. "Other" holds the rest, the rows
     * that relate none and those of the records that they may not.
     *
     * @param  Builder<Model>  $matching
     * @param  BelongsTo<Model, Model>  $relation
     * @return Closure(): list<PartitionValue>
     *
     * @throws Unreadable
     */
    private function byRelated(Builder $matching, Calculation $calculation, BelongsTo $relation, string $path): Closure
    {
        $resource = $this->resources->ofModel($relation->getRelated()::class);
        if ($resource === null || $resource->parentResource() !== null || $resource->recordStore() !== null) {
            throw Unreadable::at($path, 'These records relate none that you may read.');
        }
        try {
            $related = $this->reach->target(Arguments::of(Tool::GetRecord, ['resource' => $resource->slug(), 'key' => '']), ProgramOperation::View);
            $this->gate->authorize($related, ProgramOperation::ViewAny);
        } catch (Throwable $refused) {
            throw Unreadable::of($refused, $path);
        }

        return function () use ($calculation, $matching, $related, $relation): array {
            $groups = $others = [];
            $rows = $calculation->rows($matching, ['halogen_key' => $relation->getForeignKeyName()])->select('halogen_key')->selectRaw($calculation->sql())->groupBy('halogen_key');
            foreach ($rows->get() as $row) {
                $key = $row->halogen_key ?? null;
                if (is_int($key) || is_string($key)) {
                    $groups[$key] = Calculation::part($row);
                } else {
                    $others[] = Calculation::part($row);
                }
            }
            $values = array_map(fn (Part $part): float => (float) $calculation->combine([$part]), $groups);
            uksort($groups, fn (int|string $a, int|string $b): int => $values[$b] <=> $values[$a] ?: $a <=> $b);
            $query = $related->resource->scopedQuery();
            $titles = [];
            foreach ($query->whereIn($query->qualifyColumn($relation->getOwnerKeyName()), array_slice(array_keys($groups), 0, self::GROUPS))->get() as $record) {
                $key = $record->getAttribute($relation->getOwnerKeyName());
                if ((is_int($key) || is_string($key)) && $this->gate->reads($related, $record)) {
                    $titles[$key] = $this->records->title($related, $record);
                }
            }
            $shown = [];
            foreach ($groups as $key => $part) {
                if (isset($titles[$key])) {
                    $shown[] = self::value($titles[$key], $calculation, [$part]);
                } else {
                    $others[] = $part;
                }
            }
            $other = self::value(Catalog::current()->message('widgets.chart.other'), $calculation, $others);

            return $other->value == 0 ? $shown : [...$shown, $other];
        };
    }

    /** @param list<Part> $parts */
    private static function value(string $label, Calculation $calculation, array $parts): PartitionValue
    {
        $value = $calculation->combine($parts) ?? 0;

        return new PartitionValue($label, is_string($value) ? (float) $value : $value);
    }

    /**
     * The format that the list gives the column's numbers, such as an amount in a currency.
     *
     * @param  Column<Model, mixed>|null  $column
     */
    private static function format(ListTable $table, ?Column $column): ?NumberFormat
    {
        $shown = $column === null ? null : array_find($table->columns, fn (TableColumn $shown): bool => $shown->column === $column);
        $format = $shown instanceof TextColumn ? $shown->toSchema(Absent::Property)->textFormat->numeric : null;

        return $format instanceof NumberFormat ? $format : null;
    }
}
