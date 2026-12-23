<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\Field;
use Halogen\Form\Select;
use Halogen\Table\Column;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\Relation;
use TypeError;

final class Declarations
{
    /** @var list<string> */
    private array $problems = [];

    /** @var array<string, array<string, array{type_name: string, type: string, nullable: bool}>>|null */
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
        foreach ($resources as $resource) {
            $this->policy($resource);
            $this->each($resource, 'form', fn (): array => $resource->resolveForm()->fields);
            $this->each($resource, 'table', fn (): array => $resource->resolveTable()->columns);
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
        // Laravel denies what a policy leaves out, without asking its `before()`.
        $missing = array_filter(['viewAny', 'create', 'update', 'delete'], fn (string $ability): bool => ! is_callable([$policy, $ability]));
        if ($missing !== []) {
            $this->problems[] = $resource::class.': '.$policy::class.' lacks '.implode(', ', array_map(fn (string $ability): string => "{$ability}()", $missing)).'.';
        }
    }

    /**
     * @param  Resource<*>  $resource
     * @param  Closure(): list<Field|Column>  $build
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
    private function item(Resource $resource, string $at, Field|Column $item): void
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
            if ($item instanceof Select && ! is_a($type, BelongsTo::class, true)) {
                $this->problems[] = "{$at} needs a BelongsTo relation, and {$relation}() is a ".class_basename($type).'.';

                return;
            }
            $related = $model->{$relation}();
            assert($related instanceof Relation);
            $holder = $related->getRelated();
        }
        $before = count($this->problems);
        $this->column($at, $holder, $name, $item->accepts());
        if ($item instanceof Field && count($this->problems) === $before) {
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", $item->problems()));
            $this->nullability($at, $model, $item);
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

    private function nullability(string $at, Model $model, Field $field): void
    {
        $column = $this->tables === null ? null : $this->columnsOf($model)[$field->name()] ?? null;
        if ($column !== null && ! $column['nullable'] && $field->mayWriteNull()) {
            $this->problems[] = "{$at} may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.";
        }
    }

    /** @return array<string, array{type_name: string, type: string, nullable: bool}> */
    private function columnsOf(Model $model): array
    {
        $key = $model->getConnection()->getName().':'.$model->getTable();

        return $this->tables[$key] ??= array_column($model->getConnection()->getSchemaBuilder()->getColumns($model->getTable()), null, 'name');
    }
}
