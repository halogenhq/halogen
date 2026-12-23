<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\Field;
use Halogen\Form\Select;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\SelectFilter;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Database\Eloquent\Relations\MorphOne;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\Relation;
use TypeError;

final class Declarations
{
    /** @var list<string> */
    private array $problems = [];

    /** @var list<class-string<Model>> The models that the panel has a resource of. */
    private array $models = [];

    /** @var array<string, array<string, array{type_name: string, type: string}>>|null */
    private ?array $tables = null;

    public function __construct(private readonly Gate $gate) {}

    /**
     * What the models declare in PHP, with no query.
     *
     * @param  iterable<Resource<*>>  $resources
     *
     * @throws InvalidDeclarations
     */
    public function check(iterable $resources): void
    {
        $this->tables = null;
        $this->run($resources);
    }

    /**
     * The columns of the migrated database too.
     *
     * @param  iterable<Resource<*>>  $resources
     *
     * @throws InvalidDeclarations
     */
    public function checkWithSchema(iterable $resources): void
    {
        $this->tables = [];
        $this->run($resources);
    }

    /** @param iterable<Resource<*>> $resources */
    private function run(iterable $resources): void
    {
        $this->problems = [];
        $resources = [...$resources];
        $this->models = array_values(array_map(fn (Resource $resource): string => $resource->model(), $resources));
        foreach ($resources as $resource) {
            $this->policy($resource);
            $this->each($resource, 'form', fn (): array => $resource->resolveForm()->fields);
            $this->each($resource, 'table', fn (): array => [...($table = $resource->resolveTable())->columns, ...$table->filters]);
            $this->list($resource);
        }
        if ($this->problems !== []) {
            throw new InvalidDeclarations($this->problems);
        }
    }

    /** @param Resource<*> $resource */
    private function policy(Resource $resource): void
    {
        $policy = $this->gate->getPolicyFor($resource->model());
        if (! is_object($policy)) {
            $this->problems[] = $resource::class.": {$resource->model()} has no policy, so the panel lets nobody reach it.";

            return;
        }
        // Laravel denies what a policy leaves out, unless its `before()` answers.
        $missing = array_filter(['viewAny', 'create', 'update', 'delete'], fn (string $ability): bool => ! is_callable([$policy, $ability]));
        if ($missing !== [] && ! is_callable([$policy, 'before'])) {
            $this->problems[] = $resource::class.': '.$policy::class.' lacks '.implode(', ', array_map(fn (string $ability): string => "{$ability}()", $missing)).'.';
        }
    }

    /**
     * @param  Resource<*>  $resource
     * @param  Closure(): list<Field|Column|Filter>  $build
     */
    private function each(Resource $resource, string $part, Closure $build): void
    {
        $at = $resource::class.'::'.$part.'()';
        try {
            $items = $build();
        } catch (TypeError $error) {
            // PHP stops at a column given for a relation, so the part's other problems wait for the next run.
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        foreach ($items as $item) {
            $this->item($resource, $at.': '.class_basename($item), $item);
        }
    }

    /** @param Resource<*> $resource */
    private function list(Resource $resource): void
    {
        try {
            $table = $resource->resolveTable();
        } catch (TypeError) {
            return;
        }
        $at = $resource::class.'::table()';
        $names = array_map(fn (Filter $filter): string => $filter->name, $table->filters);
        foreach (array_unique(array_diff_key($names, array_unique($names))) as $name) {
            $this->problems[] = "{$at}: two filters are [{$name}]. Give one a name() of its own.";
        }
        $sorted = $table->defaultSort;
        if ($sorted !== null) {
            $this->column("{$at}: defaultSort() [{$sorted->name()}]", $sorted->holder(), $sorted->name(), ValueKind::cases());
        }
    }

    /** @param Resource<*> $resource */
    private function item(Resource $resource, string $at, Field|Column|Filter $item): void
    {
        $column = $item->column;
        $name = $column->name();
        $at .= $column instanceof RelatedColumn ? " [{$column->relation()}.{$name}]" : " [{$name}]";

        if ($column->model() !== $resource->model()) {
            $this->problems[] = "{$at} names a column of {$column->model()}, but the resource's model is {$resource->model()}.";

            return;
        }

        $model = new ($column->model());
        $holder = $model;
        if ($column instanceof RelatedColumn) {
            $relation = $column->relation();
            $type = $column->relationType();
            if ($type === null) {
                $this->problems[] = "{$at}: ".$model::class." declares no relation {$relation}(). A relation is a method with its return type, such as BelongsTo.";

                return;
            }
            $isToOne = is_a($type, BelongsTo::class, true) && ! is_a($type, MorphTo::class, true);
            if (! $isToOne && ($item instanceof Select || $item instanceof SelectFilter)) {
                $this->problems[] = "{$at} needs a BelongsTo relation, and {$relation}() is a ".class_basename($type).'.';

                return;
            }
            $related = $model->{$relation}();
            assert($related instanceof Relation);
            $holder = $related->getRelated();
            if (! $item instanceof Column && ! in_array($holder::class, $this->models, true)) {
                $this->problems[] = "{$at}: the panel has no resource of ".$holder::class.', whose query and policy say which records it offers.';
            }
            if ($item instanceof Column && $item->isSortable && ! $isToOne && ! is_a($type, HasOne::class, true) && ! is_a($type, MorphOne::class, true)) {
                $this->problems[] = "{$at} can't be sortable(), since {$relation}() is a ".class_basename($type).'.';
            }
            if ($item instanceof Column && $item->isSearchable && is_a($type, MorphTo::class, true)) {
                $this->problems[] = "{$at} can't be searchable(), since {$relation}() is a MorphTo.";
            }
        }
        $this->column($at, $holder, $name, $item->accepts());
        if (! $item instanceof Field && ($item instanceof Filter || $item->isSearchable || $item->isSortable) && in_array($name, $holder->getHidden(), true)) {
            $this->problems[] = "{$at} would tell what ".$holder::class.' hides.';
        }
        if ($item instanceof Filter) {
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}.", $item->problems()));

            return;
        }

        if ($item->ability !== null) {
            $policy = $this->gate->getPolicyFor($model);
            if (! is_object($policy)) {
                $this->problems[] = "{$at} asks for the ability [{$item->ability}], and ".$model::class.' has no policy.';
            } elseif (! is_callable([$policy, $item->ability])) {
                $this->problems[] = "{$at} asks for the ability [{$item->ability}], which ".$policy::class.' lacks.';
            }
        }
    }

    /** @param list<ValueKind> $accepted */
    private function column(string $at, Model $model, string $name, array $accepted): void
    {
        $cast = $model->getCasts()[$name] ?? null;
        $kind = $cast === null ? null : ValueKind::ofCast($cast);
        if ($this->tables !== null) {
            $columns = $this->columnsOf($model);
            if (! isset($columns[$name])) {
                $this->problems[] = "{$at}: the table [{$model->getTable()}] has no column [{$name}].";

                return;
            }
            $kind ??= $cast === null ? ValueKind::ofColumn($columns[$name]) : null;
        }
        if ($kind !== null && ! in_array($kind, $accepted, true)) {
            $this->problems[] = "{$at} takes ".implode(' or ', array_column($accepted, 'value')).", and the column holds {$kind->value}.";
        }
    }

    /** @return array<string, array{type_name: string, type: string}> */
    private function columnsOf(Model $model): array
    {
        $key = $model->getConnection()->getName().':'.$model->getTable();

        return $this->tables[$key] ??= array_column($model->getConnection()->getSchemaBuilder()->getColumns($model->getTable()), null, 'name');
    }
}
