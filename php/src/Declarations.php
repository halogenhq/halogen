<?php

declare(strict_types=1);

namespace Halogen;

use Closure;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Condition;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\MorphKey;
use Halogen\Form\OfferedRecords;
use Halogen\Form\Select;
use Halogen\Schema\Expr;
use Halogen\Schema\Operation;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\SelectFilter;
use Halogen\Tenancy\Tenant;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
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
     * @param  list<string>  $problems  Those of the panel's own settings.
     *
     * @throws InvalidDeclarations
     */
    public function check(iterable $resources, ?string $tenants = null, array $problems = []): void
    {
        $this->tables = null;
        $this->run([...$resources], $tenants, $problems);
    }

    /**
     * The columns of the migrated database too.
     *
     * @param  iterable<Resource<*>>  $resources
     * @param  class-string<Model&Tenant>|null  $tenants
     * @param  list<string>  $problems  Those of the panel's own settings.
     *
     * @throws InvalidDeclarations
     */
    public function checkWithSchema(iterable $resources, ?string $tenants = null, array $problems = []): void
    {
        $this->tables = [];
        $this->run([...$resources], $tenants, $problems);
    }

    /**
     * @param  array<Resource<*>>  $resources
     * @param  class-string<Model&Tenant>|null  $tenants
     * @param  list<string>  $problems
     */
    private function run(array $resources, ?string $tenants, array $problems): void
    {
        [$this->problems, $this->resources, $this->tenants] = [$problems, $resources, $tenants];
        foreach ($resources as $resource) {
            $this->policy($resource);
            $this->tenant($resource);
            $this->version($resource);
            if ($this->each($resource, 'form', fn (): array => $resource->resolveForm()->fields)) {
                $this->form($resource::class.'::form()', $resource, $resource->resolveForm());
            }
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
        $name = match (true) {
            $holder instanceof BelongsTo && $holder->getRelated()::class === $this->tenants => $holder->getForeignKeyName(),
            $holder instanceof BelongsToMany => $owner,
            default => null,
        };
        if ($name === $field->name()) {
            $this->problems[] = "{$at} writes the record's tenant, which the panel takes from the URL. Remove the field.";
        }
    }

    /**
     * Whether PHP could build the part at all.
     *
     * @param  Resource<*>  $resource
     * @param  Closure(): list<Field|Column|Filter>  $build
     */
    private function each(Resource $resource, string $part, Closure $build): bool
    {
        $at = $resource::class.'::'.$part.'()';
        try {
            $items = $build();
        } catch (TypeError $error) {
            // PHP stops at a column given for a relation, so the part's other problems wait for the next run.
            $this->problems[] = "{$at}: {$error->getMessage()}";

            return false;
        }
        $names = array_map(fn (Field $field): string => $field->name(), array_filter($items, fn (Field|Column|Filter $item): bool => $item instanceof Field && $item->column->model() === $resource->model() && $this->isNamed($item)));
        foreach ($items as $item) {
            $this->item($resource, $at.': '.($item instanceof MorphKey ? 'MorphToSelect' : class_basename($item)), $item);
            if ($item instanceof Select && array_diff($item->parentsOfOptions(), $names) !== []) {
                $this->problems[] = "{$at}: Select [{$item->name()}] finds its options from [".implode('], [', array_diff($item->parentsOfOptions(), $names)).'], which the form has no field of.';
            }
        }

        return true;
    }

    /** @param Resource<*> $resource */
    private function form(string $at, Resource $resource, Form $form): void
    {
        $written = array_merge([], ...array_map(fn (Operation $operation): array => self::repeated(array_filter(
            $form->fields,
            fn (Field $field): bool => $this->isNamed($field) && $field->writesOn($operation),
        )), [Operation::Create, Operation::Edit]));
        foreach (array_unique($written) as $name) {
            $this->problems[] = "{$at}: two fields write [{$name}] on one page. Keep one, or hide one there.";
        }
        $abilities = [];
        foreach ($form->layouts() as $layout) {
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", $layout->misuses()));
            foreach (array_diff($layout->shown->abilities, $abilities) as $ability) {
                $this->ability("{$at}: ".class_basename($layout), $resource->model(), $ability);
                $abilities[] = $ability;
            }
        }
        $cycle = self::cycle(array_filter($form->fields, $this->isNamed(...)));
        if ($cycle !== []) {
            $this->problems[] = "{$at}: the conditions that hide or disable [".implode('] and [', $cycle).'] read these fields themselves, so the form never settles which of them it submits.';
        }
    }

    /**
     * Fields whose conditions read one another in a circle, or none. A layout's conditions are its fields' too.
     *
     * @param  array<Field>  $fields
     * @return list<string>
     */
    private static function cycle(array $fields): array
    {
        $reads = [];
        foreach ($fields as $field) {
            $base = $field->base();
            $conditions = array_filter([$base->visibleWhen, $base->hiddenWhen, $base->disabledWhen], fn (mixed $condition): bool => $condition instanceof Expr);
            $reads[$field->name()] = array_merge($reads[$field->name()] ?? [], ...array_map(Condition::fields(...), array_values($conditions)));
        }
        // Those that read none of the rest, or that none of the rest reads, are in no circle.
        do {
            $before = count($reads);
            $read = array_merge([], ...array_values($reads));
            $reads = array_filter($reads, fn (array $names, int|string $name): bool => array_intersect_key(array_flip($names), $reads) !== [] && in_array((string) $name, $read, true), ARRAY_FILTER_USE_BOTH);
        } while (count($reads) < $before);

        return array_map(strval(...), array_keys($reads));
    }

    /**
     * @param  array<Field>  $fields
     * @return list<string>
     */
    private static function repeated(array $fields): array
    {
        $names = array_map(fn (Field $field): string => $field->name(), $fields);

        return array_values(array_unique(array_diff_key($names, array_unique($names))));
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
            $needed = match (true) {
                $item instanceof ChoosesRecords && $item->link() !== null => BelongsToMany::class,
                $item instanceof Field || $item instanceof SelectFilter => BelongsTo::class,
                default => null,
            };
            if ($needed === BelongsTo::class && ! $isToOne || $needed === BelongsToMany::class && ! is_a($type, BelongsToMany::class, true)) {
                $this->problems[] = "{$at} needs a ".class_basename($needed)." relation, and {$relation}() is a ".class_basename($type).'.';

                return;
            }
            $related = $model->{$relation}();
            assert($related instanceof Relation);
            $holder = $related->getRelated();
            if (! $item instanceof Column && $this->resourceOf($holder::class) === null) {
                $this->problems[] = $this->unlisted($at, $holder::class);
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
            foreach ($item instanceof MorphKey ? $item->types : ($item instanceof ChoosesRecords ? array_filter([$item->relatedRecords()]) : []) as $offered) {
                if ($item instanceof MorphKey && $this->resourceOf($offered->model) === null) {
                    $this->problems[] = $this->unlisted($at, $offered->model);
                }
                $this->offered($at, $resource, $offered);
            }
        }
        if (! $item instanceof Field && ($item instanceof Filter || $item->isSearchable || $item->isSortable) && in_array($name, $holder->getHidden(), true)) {
            $this->problems[] = "{$at} would tell what ".$holder::class.' hides.';
        }
        if ($item instanceof Filter) {
            array_push($this->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}.", $item->problems()));

            return;
        }

        foreach (array_unique(array_filter($item instanceof Field ? [...$item->abilities, $item->editableAbility] : [$item->ability])) as $ability) {
            $this->ability($at, $model::class, $ability);
        }
    }

    /** @param class-string<Model> $model */
    private function ability(string $at, string $model, string $ability): void
    {
        $policy = $this->gate->getPolicyFor($model);
        if (! is_object($policy)) {
            $this->problems[] = "{$at} asks for the ability [{$ability}], and {$model} has no policy.";
        } elseif (! is_callable([$policy, $ability])) {
            $this->problems[] = "{$at} asks for the ability [{$ability}], which ".$policy::class.' lacks.';
        }
    }

    /**
     * The columns that a field's rules read beside its own.
     *
     * @param  Resource<*>  $resource
     */
    private function others(string $at, Resource $resource, Field $field): void
    {
        $others = $field->reads === [] ? [] : array_filter($resource->resolveForm()->fields, $this->isNamed(...));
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

    /** @param Resource<*> $resource */
    private function offered(string $at, Resource $resource, OfferedRecords $offered): void
    {
        $related = $this->resourceOf($offered->model);
        if ($related === null) {
            return;
        }
        $model = new ($offered->model);
        $settings = $offered->settings;
        $this->column("{$at}, by [{$offered->title}]", $model, $offered->title, [ValueKind::Text]);
        if ($offered->parent !== null) {
            $this->column("{$at}, nested by [{$offered->parent}]", $model, $offered->parent, [ValueKind::Text, ValueKind::Number]);
        }
        foreach ($settings->searched as $column) {
            if ($column->holder()::class !== $offered->model) {
                $this->problems[] = "{$at} searches [{$column->name()}] of ".$column->holder()::class.", and it offers records of {$offered->model}.";

                continue;
            }
            $this->column("{$at}, searched by [{$column->name()}]", $model, $column->name(), ValueKind::cases());
        }
        foreach ([$offered->title, ...array_map(fn ($column): string => $column->name(), $settings->searched)] as $name) {
            if (in_array($name, $model->getHidden(), true)) {
                $this->problems[] = "{$at} would tell what {$offered->model} hides, its [{$name}].";
            }
        }
        if ($settings->ignoresRecord && $offered->model !== $resource->model()) {
            $this->problems[] = "{$at} offers records of {$offered->model}, which the form doesn't edit: drop `ignoreRecord()`.";
        }
        if ($settings->createForm !== null) {
            $this->createForm("{$at}: createOptionFormUsing()", $related, $offered);
        }
    }

    /** @param Resource<*> $related */
    private function createForm(string $at, Resource $related, OfferedRecords $offered): void
    {
        $form = $offered->createForm();
        if ($form === null) {
            $this->problems[] = "{$at} returns no Form.";

            return;
        }
        $this->form($at, $related, $form);
        $own = [];
        foreach ($related->resolveForm()->fields as $field) {
            $own[$field->name()] = $field;
        }
        $names = array_map(fn (Field $field): string => $field->name(), array_filter($form->fields, $this->isNamed(...)));
        $unknown = array_diff($names, array_keys($own));
        $missing = array_diff(array_keys(array_filter($own, fn (Field $field): bool => $field->requiresOn(Operation::Create) && $field->writesOn(Operation::Create) && $field->defaults() === [])), $names);
        if ($unknown !== []) {
            $this->problems[] = "{$at} has [".implode('], [', $unknown).'], which '.$related::class."'s own form lacks.";
        }
        if ($missing !== []) {
            $this->problems[] = "{$at} leaves out [".implode('], [', $missing).'], which '.$related::class.' requires.';
        }
        foreach ($form->fields as $field) {
            $this->item($related, "{$at}: ".class_basename($field), $field);
        }
    }

    /**
     * @param  class-string<Model>  $model
     * @return Resource<*>|null
     */
    private function resourceOf(string $model): ?Resource
    {
        return array_find($this->resources, fn (Resource $resource): bool => $resource->model() === $model);
    }

    /** @param class-string<Model> $model */
    private function unlisted(string $at, string $model): string
    {
        return "{$at}: the panel has no resource of {$model}, whose query and policy say which records it offers.";
    }

    // A field of a relation that the model lacks, or of another kind, can't tell its name.
    private function isNamed(Field $field): bool
    {
        return ! $field->column instanceof RelatedColumn || is_a($field->column->relationType() ?? '', BelongsTo::class, true);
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
