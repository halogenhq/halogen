<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\Field;
use Halogen\Form\Select;
use Halogen\Table\Column;
use Halogen\Tenancy\Tenant;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\Relation;
use LogicException;
use TypeError;

final class Declarations
{
    /** @var list<string> */
    private array $problems = [];

    /** @var array<string, array<string, array{type_name: string, type: string}>>|null */
    private ?array $tables = null;

    /** @var array<Resource<*>> */
    private array $resources = [];

    /** @var class-string<Model&Tenant>|null */
    private ?string $tenants = null;

    public function __construct(private readonly Gate $gate) {}

    /**
     * What the models declare in PHP, with no query.
     *
     * @param  iterable<Resource<*>>  $resources
     * @param  class-string<Model&Tenant>|null  $tenants
     *
     * @throws InvalidDeclarations
     */
    public function check(iterable $resources, ?string $tenants = null): void
    {
        $this->tables = null;
        $this->run([...$resources], $tenants);
    }

    /**
     * The columns of the migrated database too.
     *
     * @param  iterable<Resource<*>>  $resources
     * @param  class-string<Model&Tenant>|null  $tenants
     *
     * @throws InvalidDeclarations
     */
    public function checkWithSchema(iterable $resources, ?string $tenants = null): void
    {
        $this->tables = [];
        $this->run([...$resources], $tenants);
    }

    /**
     * @param  array<Resource<*>>  $resources
     * @param  class-string<Model&Tenant>|null  $tenants
     */
    private function run(array $resources, ?string $tenants): void
    {
        [$this->problems, $this->resources, $this->tenants] = [[], $resources, $tenants];
        foreach ($resources as $resource) {
            $this->policy($resource);
            $this->tenant($resource);
            $this->version($resource);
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
        // Laravel denies what a policy leaves out, unless its `before()` answers.
        $missing = array_filter(['viewAny', 'create', 'update', 'delete'], fn (string $ability): bool => ! is_callable([$policy, $ability]));
        if ($missing !== [] && ! is_callable([$policy, 'before'])) {
            $this->problems[] = $resource::class.': '.$policy::class.' lacks '.implode(', ', array_map(fn (string $ability): string => "{$ability}()", $missing)).'.';
        }
    }

    /** @param Resource<*> $resource */
    private function tenant(Resource $resource): void
    {
        $at = $resource::class;
        try {
            $owner = $resource->resolveTenantOwnershipRelationship()?->name();
            if ($this->tenants !== null && $resource->isScopedToTenant()) {
                TenantOwnership::path($resource, $this->tenants, $this->resources);
            }
        } catch (LogicException|TypeError $error) {
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return;
        }
        if ($owner !== null && $this->tenants === null) {
            $this->problems[] = "{$at}: its records belong to a tenant through {$owner}(), and the panel has no tenants. Name them with `tenant()`.";
        }
        if ($owner !== null && ! $resource->isScopedToTenant()) {
            $this->problems[] = "{$at}: it names what holds its tenant, {$owner}(), and shares its records between the tenants. Keep one of the two.";
        }
        // A field that chooses one of the model's records asks the first.
        $first = array_find($this->resources, fn (Resource $other): bool => $other->model() === $resource->model());
        if ($this->tenants !== null && $first !== null && $first->isScopedToTenant() !== $resource->isScopedToTenant()) {
            $this->problems[] = "{$at}: it and ".$first::class." share a model, and only one of them keeps to the tenant's records.";
        }
    }

    /** @param Resource<*> $resource */
    private function version(Resource $resource): void
    {
        $column = $resource->resolveVersion();
        if ($column === null) {
            return;
        }
        $at = $resource::class."::version(): [{$column->name()}]";
        if ($column->model() !== $resource->model()) {
            $this->problems[] = "{$at} names a column of {$column->model()}, but the resource's model is {$resource->model()}.";

            return;
        }
        $this->column($at, new ($resource->model()), $column->name(), [ValueKind::Number]);
    }

    /** @param Resource<*> $resource */
    private function tenantField(string $at, Resource $resource, Field $field): void
    {
        $owner = $resource->isScopedToTenant() ? $resource->resolveTenantOwnershipRelationship()?->name() : null;
        $holder = $owner === null ? null : (new ($resource->model()))->{$owner}();
        if ($holder instanceof BelongsTo && $holder->getRelated()::class === $this->tenants && $holder->getForeignKeyName() === $field->name()) {
            $this->problems[] = "{$at} writes the record's tenant, which the panel takes from the URL. Remove the field.";
        } elseif ($field instanceof Select && ! array_any($this->resources, fn (Resource $other): bool => $other->model() === $field->belongsTo()->getRelated()::class)) {
            $this->problems[] = "{$at} chooses a ".$field->belongsTo()->getRelated()::class.', and no resource of the panel says which tenant owns each. Add one.';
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
        $this->column($at, $holder, $name, $item->accepts());
        if ($item instanceof Field && $this->tenants !== null) {
            $this->tenantField($at, $resource, $item);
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
