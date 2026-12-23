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
use Halogen\Tenancy\Tenant;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\HasOne;
use Illuminate\Database\Eloquent\Relations\MorphOne;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use Illuminate\Database\Eloquent\Relations\Relation;
use LogicException;
use TypeError;

final class Declarations
{
    /** @var list<string> */
    private array $problems = [];

    /** @var array<string, array<string, array{type_name: string, type: string, nullable: bool}>>|null */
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
        // Laravel denies what a policy leaves out, without asking its `before()`.
        $missing = array_filter(['viewAny', 'create', 'update', 'delete'], fn (string $ability): bool => ! is_callable([$policy, $ability]));
        if ($missing !== []) {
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
            if (! $item instanceof Column && ! array_any($this->resources, fn (Resource $other): bool => $other->model() === $holder::class)) {
                $this->problems[] = "{$at}: the panel has no resource of ".$holder::class.', whose query and policy say which records it offers.';
            }
            if ($item instanceof Column && $item->isSortable && ! $isToOne && ! is_a($type, HasOne::class, true) && ! is_a($type, MorphOne::class, true)) {
                $this->problems[] = "{$at} can't be sortable(), since {$relation}() is a ".class_basename($type).'.';
            }
            if ($item instanceof Column && $item->isSearchable && is_a($type, MorphTo::class, true)) {
                $this->problems[] = "{$at} can't be searchable(), since {$relation}() is a MorphTo.";
            }
        }
        $before = count($this->problems);
        if (! $item instanceof Field || ! $item->isInput()) {
            $this->column($at, $holder, $name, $item->accepts());
        }
        if ($item instanceof Field && $this->tenants !== null) {
            $this->tenantField($at, $resource, $item);
        }
        if ($item instanceof Field && count($this->problems) === $before) {
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", [...$item->misuses(), ...$item->problems()]));
            $this->others($at, $resource, $item);
            $this->nullability($at, $model, $item);
        }
        if (! $item instanceof Field && ($item instanceof Filter || $item->isSearchable || $item->isSortable) && in_array($name, $holder->getHidden(), true)) {
            $this->problems[] = "{$at} would tell what ".$holder::class.' hides.';
        }
        if ($item instanceof Filter) {
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}.", $item->problems()));

            return;
        }

        foreach (array_filter([$item->ability, $item instanceof Field ? $item->editableAbility : null]) as $ability) {
            $policy = $this->gate->getPolicyFor($model);
            if (! is_object($policy)) {
                $this->problems[] = "{$at} asks for the ability [{$ability}], and ".$model::class.' has no policy.';
            } elseif (! is_callable([$policy, $ability])) {
                $this->problems[] = "{$at} asks for the ability [{$ability}], which ".$policy::class.' lacks.';
            }
        }
    }

    /**
     * The columns that a field's rules read beside its own.
     *
     * @param  Resource<*>  $resource
     */
    private function others(string $at, Resource $resource, Field $field): void
    {
        // The name of a relationship's field comes from the relation, which may be the wrong one.
        $isNamed = fn (Field $other): bool => ! $other->column instanceof RelatedColumn || is_a((string) $other->column->relationType(), BelongsTo::class, true);
        $others = $field->reads === [] ? [] : array_filter($resource->resolveForm()->fields, $isNamed);
        foreach ($field->reads as $column) {
            if ($column->model() !== $resource->model() || ! array_any($others, fn (Field $other): bool => $other->name() === $column->name())) {
                $this->problems[] = "{$at} has a rule that reads [{$column->name()}], and the form has no field of it.";
            }
        }
        foreach ($field->lookups as $lookup) {
            if ($lookup->column !== null) {
                $this->column("{$at}: {$lookup->kind->value} [{$lookup->column->name()}]", $lookup->column->holder(), $lookup->column->name(), ValueKind::cases());
            } elseif ($field->isInput()) {
                $this->problems[] = "{$at} is a value that no record holds, so no other can have it: name a column with `uniqueIn()`.";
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
