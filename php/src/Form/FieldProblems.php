<?php

declare(strict_types=1);

namespace Halogen\Form;

use Closure;
use Halogen\Accounts\AccountResource;
use Halogen\Action\Input;
use Halogen\Authorization\AbilityProblems;
use Halogen\DeclarationCheck;
use Halogen\Doctor\TableInspection;
use Halogen\Eloquent\Aggregate;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Eloquent\MisplacedColumn;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Eloquent\ValueKind;
use Halogen\Entries\Entry;
use Halogen\Files\TakesUploads;
use Halogen\Http\PageResource;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\RichEditorTool;
use Halogen\Table\Column;
use Halogen\Table\Computed;
use Halogen\Table\Filter;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\MorphTo;
use ReflectionMethod;
use TypeError;

/**
 * A field, or the column or filter of a list, against what it reads and what its form holds beside it.
 *
 * @internal
 */
final readonly class FieldProblems
{
    public function __construct(private DeclarationCheck $check) {}

    /**
     * Whether PHP could build the part at all.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Closure(): list<Field|Column|Filter>  $build
     */
    public function each(Resource $resource, string $part, Closure $build): bool
    {
        $at = DeclarationCheck::at($resource).'::'.$part.'()';
        try {
            $items = $build();
            // The fields of an item are built as they are first read.
            self::buildItems($items);
        } catch (TypeError $error) {
            // PHP stops at a column given for a relation, so the part's other problems wait for the next run.
            $this->check->problems[] = "{$at}: ".MisplacedColumn::reason($error, $resource);

            return false;
        }
        $names = array_map(fn (Field $field): string => $field->name(), array_filter($items, fn (Field|Column|Filter $item): bool => $item instanceof Field && $item->column->model() === $resource->model() && DeclarationCheck::isNamed($item)));
        foreach ($items as $item) {
            $this->item($resource, $at.': '.DeclarationCheck::kindOf($item), $item);
            $missing = $item instanceof Select ? self::missing($item, $names) : [];
            if ($missing !== []) {
                $this->check->problems[] = "{$at}: Select [{$item->name()}] finds its options from [".implode('], [', $missing).'], which the form has no field of.';
            }
        }

        return true;
    }

    /** @param array<Field|Column|Filter|Entry> $fields */
    private static function buildItems(array $fields): void
    {
        foreach ($fields as $field) {
            foreach ($field instanceof ListField ? $field->itemForms() : [] as $form) {
                self::buildItems($form->form->fields);
            }
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Field>|null  $form  The fields beside it, where they aren't the resource's own.
     */
    public function item(Resource $resource, string $at, Field|Column|Filter $item, ?array $form = null): void
    {
        $column = $item->column;
        $name = $item instanceof Filter && $column === null ? $item->name : (string) $column?->name();
        // A list of related records names no column of theirs.
        $at .= $column instanceof RelatedColumn ? ' ['.implode('.', array_filter([$column->relation(), $name])).']' : " [{$name}]";
        if ($item instanceof Column && $resource instanceof ManagedResource && ManagedResource::isOfJoinRow($column)) {
            $this->check->managers->joinRowColumn($resource, $at, $item);

            return;
        }

        if ($column !== null && ! $column instanceof Computed) {
            if ($column->model() !== $resource->model()) {
                $this->check->problems[] = "{$at} names a column of {$column->model()}, but the resource's model is {$resource->model()}. Take it from the method's argument.";

                return;
            }
            $isRead = match (true) {
                $column instanceof Aggregate => $this->check->columns->aggregate($at, $item, $column),
                $column instanceof RelatedTrend => $this->check->columns->trend($at, $column),
                default => $this->source($resource, $at, $item, $column, $form ?? $resource->resolveForm()->fields),
            };
            if (! $isRead) {
                return;
            }
        }
        if ($item instanceof Column) {
            $this->check->tables->tableColumn($resource, $at, $item);
        } elseif ($item instanceof Filter) {
            array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}.", $item->problems()));
        } else {
            foreach (array_unique(array_filter([...$item->abilities, $item->editableAbility])) as $ability) {
                $this->check->abilities->itemAbility($at, $resource, $ability);
            }
        }
    }

    /** @return list<string> What is wrong with the field alone. */
    public function own(Field $field): array
    {
        $hasNoTaker = $field instanceof CustomField && $field->takesFiles() && $field->related === null && ! $this->check->isOfAction;

        return [...$field->misuses(), ...$field->problems(), ...($hasNoTaker ? ['uploads files, which only `CustomField::related()` has a class to take, or an action.'] : [])];
    }

    /**
     * Whether the model has what the item reads, so that the item's own settings are worth a check.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  ModelColumn<Model|Input, mixed>|RelatedColumn<*, mixed>  $column
     * @param  list<Field>  $form
     */
    private function source(Resource $resource, string $at, Field|Column|Filter $item, ModelColumn|RelatedColumn $column, array $form): bool
    {
        $name = $column->name();
        $holder = $column instanceof RelatedColumn ? $this->check->columns->related($at, $column, $item) : $column->holder();
        if ($holder === null) {
            return false;
        }
        if ($column instanceof RelatedColumn && $item instanceof Column) {
            $relation = $column->relation();
            $type = $column->relationType();
            if ($item->isSortable && ! $this->check->columns->isToOne($type)) {
                $this->check->problems[] = "{$at} can't be sortable(), since {$relation}() is a ".class_basename((string) $type).'.';
            }
            if ($item->isSearchable && is_a((string) $type, MorphTo::class, true)) {
                $this->check->problems[] = "{$at} can't be searchable(), since {$relation}() is a MorphTo.";
            }
        }
        $before = count($this->check->problems);
        if ($item instanceof Field && $item->related !== null) {
            $this->relatedValue($at, $resource, $item, $column);
        }
        $isRelated = $item instanceof RelatedRecord || $item instanceof Repeater && ! $item->isJson() || $item instanceof Field && $item->related !== null;
        if (! $isRelated && (! $item instanceof Field || ! $item->isInput())) {
            // A hook may take a value away before the save, which no table shows.
            $served = $this->check->served;
            $this->check->served = $served !== null && $item instanceof Field && self::hooksWrites($served) ? null : $served;
            $column instanceof RelatedColumn ? $this->check->columns->relatedColumn($at, $holder, $name, $item->accepts()) : $this->check->columns->column($at, $holder, $name, $item->accepts());
            $this->check->served = $served;
        }
        if ($item instanceof Field && $this->check->tenants !== null) {
            $this->tenantField($at, $resource, $item);
            if ($item->name() === $resource->parentLink()?->getForeignKeyName()) {
                $this->check->problems[] = "{$at} writes the parent of a nested record, which the panel takes from the URL. Remove the field.";
            }
        }
        $this->upload($at, $resource, $item);
        if ($item instanceof Field && count($this->check->problems) === $before) {
            array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", $this->own($item)));
            $this->others($at, $form, $resource->model(), $item);
            // The server alone writes the names of a file field's uploads.
            if (! $isRelated && ! array_any($form, fn (Field $field): bool => $field instanceof FileUpload && $field->names?->name() === $item->name())) {
                $this->check->columns->nullability($at, new ($resource->model()), $item);
                $this->blankTwice($at, $resource, $item);
            }
            foreach ($item instanceof MorphKey ? $item->types : ($item instanceof ChoosesRecords ? array_filter([$item->relatedRecords()]) : []) as $offered) {
                if ($item instanceof MorphKey && $this->check->resourceOf($offered->model) === null) {
                    $this->check->problems[] = $this->check->unlisted($at, $offered->model);
                }
                $this->offered($at, $resource, $offered);
            }
            if ($item instanceof ListField) {
                $this->check->items->items($at, $resource, $item);
            }
            if ($item instanceof RelatedRecord) {
                $this->check->items->relatedRecord($at, $resource, $item, $form);
            }
            if ($item instanceof RichEditor) {
                $this->check->items->editor($at, $resource, $item);
            }
        }
        if (($item instanceof Filter || $item instanceof Column && ($item->isSearchable || $item->isSortable)) && in_array($name, $holder->getHidden(), true)) {
            $this->check->problems[] = "{$at} would tell what ".$holder::class.' hides. Name another column, or take it off `$hidden`.';
        }

        return true;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  ModelColumn<Model|Input, mixed>|RelatedColumn<*, mixed>  $column
     */
    private function relatedValue(string $at, Resource $resource, Field $field, ModelColumn|RelatedColumn $column): void
    {
        $name = $field->name();
        if ($resource instanceof PageResource || $resource->recordStore() !== null) {
            $this->check->problems[] = "{$at} keeps its value beside a record of the database, and this form saves none.";

            return;
        }
        if (! $column instanceof ModelColumn || ! $column->isInput) {
            $this->check->problems[] = "{$at} keeps its value in a table of its own: name it with `input()`, since it's no column of the model.";
        } elseif ($this->check->readsTables && isset($this->check->columns->columnsOf($column->holder())[$name]) || method_exists($column->holder(), $name)) {
            $this->check->problems[] = "{$at} keeps its value in a table of its own, and the model has a column or a relation of that name. Rename the field.";
        }
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at}: {$problem}", $field->related?->problems() ?? []));
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function tenantField(string $at, Resource $resource, Field $field): void
    {
        $owner = $resource->isScopedToTenant() ? $resource->resolveTenantOwnershipRelationship()?->name() : null;
        $holder = $owner === null ? null : (new ($resource->model()))->{$owner}();
        $name = match (true) {
            $holder instanceof BelongsTo && $holder->getRelated()::class === $this->check->tenants => $holder->getForeignKeyName(),
            $holder instanceof BelongsToMany => $owner,
            default => null,
        };
        if ($name === $field->name()) {
            $this->check->problems[] = "{$at} writes the record's tenant, which the panel takes from the URL. Remove the field.";
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function upload(string $at, Resource $resource, Field|Column|Filter $item): void
    {
        foreach ($item instanceof Field ? FormTree::declared([$item]) : [] as $field) {
            if (! $field instanceof TakesUploads || ! $field->takesFiles()) {
                continue;
            }
            $isOfPage = $resource instanceof PageResource;
            // A page keeps the path of an upload in its data, and its item or its text has none that it could serve.
            $isTaken = ! $resource instanceof AccountResource && (! $isOfPage || $field === $item && ! $field instanceof RichEditor);
            $this->check->hasUploads = $this->check->hasUploads || $isTaken;
            if ($isTaken || $field instanceof RichEditor && ! $field->offers(RichEditorTool::AttachFiles)) {
                continue;
            }
            $of = $field === $item ? $at : "{$at}: ".DeclarationCheck::kindOf($field)." [{$field->name()}]";
            $this->check->problems[] = match (true) {
                $resource instanceof AccountResource => "{$of} uploads a file, which only a user who logged in can.",
                ! $field instanceof RichEditor && $isOfPage => "{$of} uploads a file, which an item of a page's form doesn't take. Put the field beside the list.",
                default => "{$of} attaches images, which a page has no record to keep for. Leave the attachFiles tool out of its toolbarButtons().",
            };
        }
    }

    /**
     * A field of an action's modal or of a page.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  class-string<Input>  $input
     * @param  list<Field>  $fields  Those of the form.
     */
    public function input(Resource $resource, string $at, string $input, array $fields, Field $field): void
    {
        $column = $field->column;
        if ($field instanceof RelatedRecord) {
            return;
        }
        if ($field instanceof Repeater && ! $field->isJson()) {
            $this->check->problems[] = "{$at} writes related records with the record's own form, and an action has none: keep its items in the action's input.";

            return;
        }
        if ($column instanceof RelatedColumn) {
            // A page has no model of its own.
            if ($column->model() !== $resource->model() && ! $resource instanceof PageResource) {
                $this->check->problems[] = "{$at} names a relation of {$column->model()}, but the resource's model is {$resource->model()}. Take it from the method's argument.";
            } else {
                $this->check->columns->related($at, $column, $field);
            }
        } elseif (! $column->isOfAction()) {
            $this->check->problems[] = "{$at} names a column of {$column->model()}. A modal's field fills the action's input: take it from the closure's first argument.";

            return;
        } else {
            $this->held($at, $field, $column);
        }
        $this->upload($at, $resource, $field);
        array_push($this->check->problems, ...array_map(fn (string $problem): string => "{$at} {$problem}", $this->own($field)));
        $this->others($at, $fields, $input, $field);
        foreach (array_unique(array_filter([...$field->abilities, $field->editableAbility])) as $ability) {
            $this->check->abilities->ability($at, AbilityProblems::gated($resource), $ability, takesRecord: false);
        }
        $this->check->abilities->newTags($at, $field);
        if ($field instanceof ListField) {
            $this->check->items->items($at, $resource, $field);
        }
        if ($field instanceof RichEditor) {
            $this->check->items->editor($at, $resource, $field);
        }
    }

    /**
     * What an input's own type tells of the field's value.
     *
     * @param  ModelColumn<Model|Input, mixed>  $column
     */
    public function held(string $at, Field $field, ModelColumn $column): void
    {
        $cast = $column->cast();
        $kind = $cast === null ? null : ValueKind::ofCast($cast);
        if ($kind !== null && ! in_array($kind, $field->accepts(), true)) {
            $this->check->problems[] = "{$at} takes ".implode(' or ', array_column($field->accepts(), 'value')).", and the input holds {$kind->value}.";
        }
    }

    /** @param list<Field> $form */
    public function parents(string $at, array $form, Field $field): void
    {
        $missing = $field instanceof Select ? self::missing($field, array_map(fn (Field $one): string => $one->name(), array_filter($form, DeclarationCheck::isNamed(...)))) : [];
        if ($missing !== []) {
            $this->check->problems[] = "{$at} finds its options from [".implode('], [', $missing).'], which the form has no field of.';
        }
    }

    /**
     * The fields beside a select that its options need and the form lacks. `FormProblems` checks those of a form around.
     *
     * @param  array<string>  $names
     * @return array<string>
     */
    private static function missing(Select $select, array $names): array
    {
        return array_filter(array_diff($select->parentsOfOptions(), $names), fn (string $name): bool => ! str_starts_with($name, FieldValue::OUTER));
    }

    /**
     * What a field's rules read beside its own column.
     *
     * @param  list<Field>  $form  The fields beside it.
     * @param  class-string<Model|Input>  $model  What the form fills.
     */
    public function others(string $at, array $form, string $model, Field $field): void
    {
        $others = $field->reads === [] ? [] : array_filter($form, DeclarationCheck::isNamed(...));
        foreach ($field->reads as $column) {
            if ($column->model() !== $model || ! array_any($others, fn (Field $other): bool => $other->name() === $column->name())) {
                $this->check->problems[] = "{$at} has a rule that reads [{$column->name()}], and the form has no field of it. Add the field.";
            }
        }
        foreach ($field->lookups as $lookup) {
            if ($lookup->column !== null) {
                $this->check->columns->column("{$at}: {$lookup->kind->value} [{$lookup->column->name()}]", $lookup->column->holder(), $lookup->column->name(), ValueKind::cases());
            } elseif ($field->isInput() || $field->related !== null || is_a($model, Input::class, true)) {
                $this->check->problems[] = "{$at} is a value that no record holds, so no other can have it: name a column with `uniqueIn()`.";
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function offered(string $at, Resource $resource, OfferedRecords $offered): void
    {
        $related = $this->check->resourceOf($offered->model);
        if ($related === null) {
            return;
        }
        $model = new ($offered->model);
        $settings = $offered->settings;
        $this->check->columns->relatedColumn("{$at}, by [{$offered->title}]", $model, $offered->title, [ValueKind::Text]);
        if ($offered->parent !== null) {
            $this->check->columns->column("{$at}, nested by [{$offered->parent}]", $model, $offered->parent, [ValueKind::Text, ValueKind::Number]);
        }
        foreach ($settings->searched as $column) {
            if ($column->holder()::class !== $offered->model) {
                $this->check->problems[] = "{$at} searches [{$column->name()}] of ".$column->holder()::class.", and it offers records of {$offered->model}.";

                continue;
            }
            $this->check->columns->column("{$at}, searched by [{$column->name()}]", $model, $column->name(), ValueKind::cases());
        }
        foreach ([$offered->title, ...array_map(fn ($column): string => $column->name(), $settings->searched)] as $name) {
            if (in_array($name, $model->getHidden(), true)) {
                $this->check->problems[] = "{$at} would tell what {$offered->model} hides, its [{$name}].";
            }
        }
        if ($settings->ignoresRecord && $offered->model !== $resource->model()) {
            $this->check->problems[] = "{$at} offers records of {$offered->model}, which the form doesn't edit: drop `ignoreRecord()`.";
        }
        if (($settings->createsOption || $settings->editsOption) && ! $related->isPlaced()) {
            $this->check->problems[] = "{$at} opens an option form of ".$related::class.', whose records are nested under a parent that the form names nowhere. Drop createOptionForm() and editOptionForm().';
        }
        if ($settings->createForm !== null) {
            $this->check->forms->createForm("{$at}: createOptionFormUsing()", $related, $offered);
        }
    }

    /**
     * `unique()` lets a blank text pass, and the index takes only one unless it is null.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function blankTwice(string $at, Resource $resource, Field $field): void
    {
        $model = new ($resource->model());
        $name = $field->name();
        if (! isset($field->lookups['unique']) || ! $field->mayWriteEmptyText() || self::hooksWrites($resource) || $model->hasSetMutator($name) || $model->hasAttributeSetMutator($name) || ! $this->check->columns->isNullable($model, $name)) {
            return;
        }
        $keys = [[$name], ...array_map(fn (string $owner): array => [$name, $owner], array_filter([TableInspection::ownerKey($resource, $model, $this->check->tenants)]))];
        /** @var list<array{columns: list<string>, unique: bool}> $indexes */
        $indexes = $model->getConnection()->getSchemaBuilder()->getIndexes($model->getTable());
        if (array_any($indexes, fn (array $index): bool => $index['unique'] && array_any($keys, fn (array $key): bool => count($key) === count($index['columns']) && array_diff($key, $index['columns']) === []))) {
            $this->check->problems[] = "{$at} is unique and may be left blank: add `nullable()`, or a second blank value breaks its unique index.";
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private static function hooksWrites(Resource $resource): bool
    {
        return array_any(
            ['mutateBeforeFill', 'mutateBeforeCreate', 'mutateBeforeSave', 'beforeCreate', 'beforeSave', 'createRecord', 'saveRecord'],
            fn (string $hook): bool => $resource instanceof ManagedResource
                ? $resource->registered->overrides($hook)
                : (new ReflectionMethod($resource, $hook))->getDeclaringClass()->getName() !== Resource::class,
        );
    }
}
