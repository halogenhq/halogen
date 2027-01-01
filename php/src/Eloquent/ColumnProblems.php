<?php

declare(strict_types=1);

namespace Halogen\Eloquent;

use Closure;
use Halogen\DeclarationCheck;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Entries\Entry;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\I18n\Translations;
use Halogen\Resource;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\SelectFilter;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Database\Eloquent\Relations\MorphOne;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\Relation as EloquentRelation;
use Illuminate\Database\QueryException;
use Illuminate\Support\Str;
use Throwable;

/**
 * A column that a declaration names, against its model and, where the check reads them, the migrated tables.
 *
 * @internal
 */
final readonly class ColumnProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /** @param list<ValueKind> $accepted */
    public function column(string $at, Model $model, string $name, array $accepted): void
    {
        $cast = $model->getCasts()[$name] ?? null;
        $kind = $cast === null ? null : ValueKind::ofCast($cast);
        if ($this->check->readsTables) {
            $columns = $this->columnsOf($model);
            if (! isset($columns[$name])) {
                $this->check->problems[] = $this->check->missing[] = $columns === []
                    ? "The database has no table [{$model->getTable()}], which ".$model::class.' reads: run its migration.'
                    : "{$at}: the table [{$model->getTable()}] has no column [{$name}].".self::suggestion(self::nearest($name, array_keys($columns)));

                return;
            }
            $kind ??= $cast === null ? ValueKind::ofColumn($columns[$name]) : null;
        } elseif ($this->check->served !== null) {
            $this->misspelt($at, $model, $name, $this->check->served);
        }
        if ($kind !== null && ! in_array($kind, $accepted, true)) {
            $this->check->problems[] = "{$at} takes ".implode(' or ', array_column($accepted, 'value')).", and the column holds {$kind->value}. Take another column, or cast it in the model.";
        }
    }

    /**
     * Refuses a name only where a column has nearly the same and nothing else could give the value, so that no page fails
     * that works. The doctor and the panel's test report every name that a table lacks.
     *
     * @param  \Halogen\Resource<Model>  $served
     */
    private function misspelt(string $at, Model $model, string $name, Resource $served): void
    {
        try {
            $columns = $this->columnsOf($model);
        } catch (QueryException) {
            // The page may read another database than this table's.
            return;
        }
        $nearest = isset($columns[$name]) ? null : self::nearest($name, array_keys($columns));
        if ($nearest === null || self::isComputed($model, $name) || self::selectsItsOwn($model::class === $served->model() ? $served->scopedQuery(...) : $model->newQuery(...))) {
            return;
        }
        $this->check->problems[] = $this->check->missing[] = "{$at}: the table [{$model->getTable()}] has no column [{$name}].".self::suggestion($nearest);
    }

    /** Whether the model itself makes the value, or takes it apart. */
    private static function isComputed(Model $model, string $name): bool
    {
        $cast = Str::before((string) ($model->getCasts()[$name] ?? ''), ':');

        return $model->hasGetMutator($name) || $model->hasSetMutator($name) || $model->hasAttributeMutator($name) || class_exists($cast) && ! enum_exists($cast);
    }

    /** @param Closure(): Builder<covariant Model> $query */
    private static function selectsItsOwn(Closure $query): bool
    {
        try {
            return $query()->toBase()->columns !== null;
        } catch (Throwable) {
            // The host's query may need the user, whom nothing has read yet.
            return true;
        }
    }

    /** @param list<string> $names */
    private static function nearest(string $name, array $names): ?string
    {
        // Symfony's console allows a third of the name, which is too little for `titel` to find `title`.
        $distances = array_filter(array_combine($names, array_map(fn (string $other): int => levenshtein($name, $other), $names)), fn (int $distance): bool => $distance <= max(2, strlen($name) / 3));

        return $distances === [] ? null : (string) array_search(min($distances), $distances, true);
    }

    private static function suggestion(?string $nearest): string
    {
        return $nearest === null ? '' : " Did you mean [{$nearest}]?";
    }

    /** @return array<string, array{type_name: string, type: string, nullable: bool}> */
    public function columnsOf(Model $model): array
    {
        $key = $model->getConnection()->getName().':'.$model->getTable();

        return $this->check->readTables[$key] ??= array_column($model->getConnection()->getSchemaBuilder()->getColumns($model->getTable()), null, 'name');
    }

    public function isNullable(Model $model, string $column): bool
    {
        // The schema builder's timestamps() may hold null, and Eloquent never leaves them so.
        $isTimestamp = $model->usesTimestamps() && in_array($column, [$model->getCreatedAtColumn(), $model->getUpdatedAtColumn()], true);

        return ! $isTimestamp && $this->check->readsTables && ($this->columnsOf($model)[$column]['nullable'] ?? false);
    }

    public function nullability(string $at, Model $model, Field $field): void
    {
        $column = ! $this->check->readsTables ? null : $this->columnsOf($model)[$field->name()] ?? null;
        if ($column !== null && ! $column['nullable'] && ! $field->isTranslatable() && $field->mayWriteNull()) {
            $this->check->problems[] = "{$at} may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.";
        }
    }

    /**
     * As `column()`, for a column of a related record, which gives a translated one as text.
     *
     * @param  list<ValueKind>  $accepted
     */
    public function relatedColumn(string $at, Model $holder, string $name, array $accepted): void
    {
        $this->column($at, $holder, $name, in_array(ValueKind::Text, $accepted, true) && $this->isTranslated($holder, $name) ? [...$accepted, ValueKind::Json] : $accepted);
    }

    public function isTranslated(Model $model, string $column): bool
    {
        return Translations::of($this->check->panel)->translates($model, $column);
    }

    /** @param class-string|null $relation */
    public function isBelongsTo(?string $relation): bool
    {
        return is_a((string) $relation, BelongsTo::class, true) && ! is_a((string) $relation, MorphTo::class, true);
    }

    /** @param class-string|null $relation */
    public function isToOne(?string $relation): bool
    {
        return $this->isBelongsTo($relation) || is_a((string) $relation, HasOne::class, true) || is_a((string) $relation, MorphOne::class, true);
    }

    /**
     * The related model that the item reads, unless it can't.
     *
     * @param  RelatedColumn<*, mixed>  $column
     */
    public function related(string $at, RelatedColumn $column, Field|Column|Filter|Entry|null $item = null): ?Model
    {
        $model = new ($column->model());
        $relation = $column->relation();
        $type = $column->relationType();
        if ($type === null) {
            $this->check->problems[] = "{$at}: ".$model::class." declares no relation {$relation}(). A relation is a method with its return type, such as BelongsTo.";

            return null;
        }
        $needed = match (true) {
            $item instanceof ChoosesRecords && $item->link() !== null => BelongsToMany::class,
            $item instanceof RelatedRecord && ! $this->isBelongsTo($type) => HasOne::class,
            $item instanceof Repeater => $item->isJoinTable ? BelongsToMany::class : HasMany::class,
            $item instanceof Field || $item instanceof SelectFilter => BelongsTo::class,
            default => null,
        };
        if ($needed === BelongsTo::class ? ! $this->isBelongsTo($type) : $needed !== null && ! is_a($type, $needed, true)) {
            $this->check->problems[] = "{$at} needs a ".class_basename($needed)." relation, and {$relation}() is a ".class_basename($type).'.';

            return null;
        }
        $related = $model->{$relation}();
        assert($related instanceof EloquentRelation);
        $holder = $related->getRelated();
        if ($this->check->resourceOf($holder::class)?->recordStore() !== null) {
            $this->check->problems[] = "{$at} reads {$relation}(), whose records a store keeps, which no query reads. Put the value on the record.";

            return null;
        }
        if (($item instanceof Field || $item instanceof Filter) && $this->check->resourceOf($holder::class) === null) {
            $this->check->problems[] = $this->check->unlisted($at, $holder::class);
        }

        return $holder;
    }

    /** A query sorts, searches and filters by a related record in itself, and it reads one database alone. */
    public function reach(string $at, Model $related, Model $model): void
    {
        if (Database::holds($model, $related)) {
            return;
        }
        $this->check->problems[] = "{$at} is read in one query with the records, and ".$related::class." is on the connection [{$related->getConnection()->getName()}], another database. The list may show it, but not sort, search or filter by it.";
    }

    public function aggregate(string $at, Field|Column|Filter|Entry $item, Aggregate $aggregate): bool
    {
        $type = $aggregate->relationType();
        if (is_a((string) $type, MorphTo::class, true)) {
            $this->check->problems[] = "{$at} can't be computed, since {$aggregate->relation()}() is a MorphTo.";

            return false;
        }
        $column = $aggregate->column();
        $holder = $column === null ? null : $this->related($at, $column);
        if ($column !== null && $holder !== null) {
            $this->column($at, $holder, $column->name(), $item->accepts());
            if (in_array($column->name(), $holder->getHidden(), true)) {
                $this->check->problems[] = "{$at} would tell what ".$holder::class.' hides. Name another column, or take it off `$hidden`.';
            }
        }

        return $column === null || $holder !== null;
    }

    public function trend(string $at, RelatedTrend $trend): bool
    {
        $holder = $this->related($at, $trend->date);
        if ($holder === null) {
            return false;
        }
        if (! $trend->isReadable()) {
            $this->check->problems[] = "{$at} draws a HasMany, a MorphMany or a relation through a join table, and {$trend->date->relation()}() is a ".class_basename((string) $trend->date->relationType()).'.';
        }
        $value = $trend->value;
        if ($value !== null && ($value->model() !== $trend->model() || $value->relation() !== $trend->date->relation())) {
            $this->check->problems[] = "{$at} draws {$trend->date->relation()}() over time and adds up {$value->relation()}(). Name a column of the first.";

            return true;
        }
        foreach (array_filter([[$trend->date, ValueKind::Date], $value === null ? null : [$value, ValueKind::Number]]) as [$column, $kind]) {
            $this->column($at, $holder, $column->name(), [$kind]);
            if (in_array($column->name(), $holder->getHidden(), true)) {
                $this->check->problems[] = "{$at} would tell what ".$holder::class.' hides. Name another column, or take it off `$hidden`.';
            }
        }
        if (ValueKind::ofCast((string) ModelCast::of($holder, $trend->date->name())) !== ValueKind::Date) {
            $this->check->problems[] = "{$at} draws [{$trend->date->name()}] over time, which needs a cast to a date or a datetime.";
        }

        return true;
    }

    /**
     * @param  class-string<Model>  $model
     * @param  ModelColumn<*, mixed>  $column
     */
    public function maximum(string $at, string $model, ModelColumn $column): void
    {
        if ($column->model() !== $model) {
            $this->check->problems[] = "{$at} names a column of {$column->model()}, and the bar shows one of {$model}.";
        } else {
            $this->column($at, $column->holder(), $column->name(), [ValueKind::Number]);
        }
    }
}
