<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\ActivityLog\ActivityRecorder;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Form\ItemForm;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasOneOrMany;
use LogicException;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/**
 * The related records and the rows of a join table that a form's repeaters edit as items.
 *
 * @internal
 */
#[Scoped]
final readonly class RelatedItems
{
    public function __construct(private PanelResources $resources, private ResourceAccess $access, private TenantOwnership $tenant) {}

    /**
     * The fields whose items no column of the record holds, by name.
     *
     * @param  list<Field>  $fields
     * @return array<string, Repeater<*>|RelatedRecord>
     */
    public static function of(array $fields): array
    {
        $lists = array_filter($fields, fn (Field $field): bool => $field instanceof RelatedRecord || $field instanceof Repeater && ! $field->isJson());

        return array_combine(array_map(fn (Repeater|RelatedRecord $list): string => $list->name(), $lists), $lists);
    }

    /**
     * What the record's columns and its related records hold of the fields, as Eloquent gives it.
     *
     * @param  list<Field>  $fields
     * @return array<string, mixed>
     */
    public function stored(Model $record, array $fields): array
    {
        $values = [];
        foreach ($fields as $field) {
            if ($field instanceof RelatedRecord || $field instanceof Repeater && ! $field->isJson()) {
                $values[$field->name()] = $field->withItems(array_map(fn (Model $row): array => $this->stored($row, $field->itemForms()[0]->form->fields), $this->rows($record, $field)));

                continue;
            }
            // A page's data stands for its record, where every field is of an input.
            $value = $field->related !== null || $field->isInput() && ! $record instanceof NoRecord ? null : $record->getAttribute($field->name());
            $values[$field->name()] = $value instanceof Arrayable ? $value->toArray() : $value;
            if ($field instanceof FileUpload && $field->names !== null) {
                $values[$field->names->name()] = $record->getAttribute($field->names->name());
            }
        }

        return $values;
    }

    /**
     * The records that the items are of, in the order of the form: a related record, or the row of a join table.
     *
     * @param  Repeater<*>|RelatedRecord  $list
     * @return list<Model>
     */
    public function rows(Model $record, Repeater|RelatedRecord $list, bool $isLocked = false): array
    {
        if (! $record->exists) {
            return [];
        }
        if ($list instanceof RelatedRecord && $list->manager !== null) {
            $row = $list->manager->joinRow($record, $isLocked);

            return $row === null ? [] : [$row];
        }
        if ($list instanceof Repeater && $list->isJoinTable) {
            $relation = $this->joinTable($record, $list);
            // The rows that `sync()` writes, one whose related record a scope hides too.
            $rows = $relation->newPivotQuery()->orderBy($relation->getQualifiedRelatedPivotKeyName())->get();

            return array_values($rows->map(function (object $held) use ($relation): Model {
                $row = $relation->newExistingPivot((array) $held);
                // The item names its related record by the record's own key.
                $row->setAttribute($relation->getRelatedKeyName(), self::relatedKey($relation, $row->getAttribute($relation->getRelatedPivotKeyName())));

                return $row->syncOriginal();
            })->all());
        }
        $relation = self::relation($record, $list);
        $query = $this->resourceOf($list)->scopedQuery();
        $key = $query->getModel()->getQualifiedKeyName();
        // A record that the user can't reach is no item, and no save deletes it.
        $query->whereIn($key, $relation->getQuery()->select($key)->toBase());
        if ($list instanceof RelatedRecord) {
            $query->limit(1);
        } elseif ($list->order() !== null) {
            $query->orderBy($query->qualifyColumn($list->order()));
        }

        return array_values($query->orderBy($key)->when($isLocked, fn ($query) => $query->lockForUpdate())->get()->all());
    }

    public function one(Model $record, RelatedRecord $field, bool $isLocked = false): ?Model
    {
        return $this->rows($record, $field, $isLocked)[0] ?? null;
    }

    /**
     * The values with the items of another record as new ones, without those that the user may not create.
     *
     * @param  list<Field>  $fields
     * @param  array<string, mixed>  $values
     * @param  list<string>  $left  Takes the labels of the repeaters whose items stay behind.
     * @return array<string, mixed>
     */
    public function copied(array $fields, array $values, array &$left): array
    {
        foreach (self::of($fields) as $name => $list) {
            $items = $values[$name] ?? null;
            if (! $list instanceof Repeater || ! is_array($items) || $items === []) {
                continue;
            }
            if (! $list->writesOn(Operation::Create) || ! $list->isJoinTable && ! $this->access->allows($this->resourceOf($list), 'create')) {
                $left[] = $list->resolvedLabel();
                $values[$name] = [];

                continue;
            }
            $form = $list->itemForms()[0];
            foreach ($items as $index => $item) {
                /** @var array<string, mixed> $item */
                unset($item[(string) $form->key]);
                $items[$index] = $this->copied($form->fields, $item, $left);
            }
            $values[$name] = $items;
        }

        return $values;
    }

    /** Whether the record has a related one, be it in the trash or out of the user's reach. */
    public static function hasOne(Model $record, RelatedRecord $field): bool
    {
        return self::relation($record, $field)->getQuery()->withoutGlobalScopes()->exists();
    }

    /**
     * Refuses to create a record that can't do without a related one, which the user may not create.
     *
     * @param  resource<Model>  $resource
     * @param  array<string, mixed>  $attributes  What the record is created with, where that is known.
     *
     * @throws AuthorizationException
     */
    public function authorizeNew(Resource $resource, array $attributes = []): void
    {
        $model = new ($resource->model());
        foreach (self::of($resource->resolveForm()->fields) as $name => $field) {
            if (! $field instanceof RelatedRecord || ! $field->isBelongsTo() || ! $field->showsOn(Operation::Create) || isset($attributes[$name]) || $this->access->allows($related = $this->resourceOf($field), 'create')) {
                continue;
            }
            $key = $field->foreignKey();
            $column = isset($attributes[$key]) ? null : array_find($model->getConnection()->getSchemaBuilder()->getColumns($model->getTable()), fn (array $column): bool => $column['name'] === $key);
            if ($column !== null && ! $column['nullable']) {
                $this->access->authorize($related, 'create');
            }
        }
    }

    /**
     * Writes the one related record, or creates it where there is none. That of a relation that the record's own key makes
     * comes before the record, and any other in the transaction of the record's own write, once it is saved.
     *
     * @param  array<string, mixed>  $item
     * @return array{array<string, mixed>, ?SavedItem} The record's key of a new related record, and what changed.
     *
     * @throws AuthorizationException
     */
    public function saveOne(Model $record, RelatedRecord $field, array $item): array
    {
        $form = $field->itemForms()[0];
        [$columns, $lists] = $this->split($form, $item);
        $row = $this->one($record, $field, isLocked: true);
        if ($field->manager !== null) {
            // The owner's policy and the related record's decide on the row, which has none.
            $was = $row === null ? null : clone $row;

            return [[], $row !== null && $row->forceFill($columns)->isDirty() && $row->save() ? new SavedItem('', $was, $row) : null];
        }
        $resource = $this->resourceOf($field);
        if ($row === null) {
            $this->access->authorize($resource, 'create');
        }
        $saved = $this->saveRow($resource, $field, $record, $row, $columns, $lists);
        $record->unsetRelation((string) $field->relation?->relation());
        $relation = $row === null ? self::relation($record, $field) : null;

        return [
            $relation instanceof BelongsTo ? [$relation->getForeignKeyName() => $saved->after?->getAttribute($relation->getOwnerKeyName())] : [],
            $saved->hasChanged() ? $saved : null,
        ];
    }

    /**
     * Creates the record of an item, or changes its row, with the items of its own lists.
     *
     * @param  resource<Model>  $resource
     * @param  Repeater<*>|RelatedRecord  $list
     * @param  array<string, mixed>  $columns
     * @param  array<string, list<array<string, mixed>>>  $lists
     */
    private function saveRow(Resource $resource, Repeater|RelatedRecord $list, Model $record, ?Model $row, array $columns, array $lists): SavedItem
    {
        $was = $row === null ? null : clone $row;
        $row ??= $this->create($resource, $list, $record, $columns);
        $isWritten = $was === null || $this->update($resource, $list, $row, $columns);
        $changed = [];
        foreach ($lists as $name => $items) {
            $under = self::of($list->itemForms()[0]->form->fields)[$name];
            $saved = $under instanceof Repeater ? $this->save($row, $under, $items) : null;
            if ($saved !== null) {
                $changed[$name] = $saved;
            }
        }
        $key = RecordKey::of($row->getKey());

        return $isWritten || $changed !== [] ? new SavedItem($key, $was, $row, $changed) : SavedItem::kept($key, $row);
    }

    /**
     * Makes the related records what the items say. Call it in the transaction of the record's own write, once it is saved.
     *
     * @param  Repeater<*>  $list
     * @param  list<array<string, mixed>>  $items
     * @return SavedItems|null Null where it changed none.
     *
     * @throws AuthorizationException
     */
    public function save(Model $record, Repeater $list, array $items): ?SavedItems
    {
        return $list->isJoinTable ? $this->sync($record, $list, $items) : $this->write($record, $list, $items);
    }

    /**
     * How many records a save with these items deletes and unlinks, those under them included.
     *
     * @param  Repeater<*>  $list
     * @param  array<array-key, mixed>  $items
     * @return array{deleted: array<class-string<Model>, int>, unlinked: array<class-string<Model>, int>}
     */
    public function dropped(Model $record, Repeater $list, array $items): array
    {
        $dropped = ['deleted' => [], 'unlinked' => []];
        $form = $list->itemForms()[0];
        $related = $list->isJoinTable ? $this->joinTable($record, $list) : null;
        $left = [];
        foreach ($this->rows($record, $list) as $row) {
            $left[self::text($related === null ? $row->getKey() : $row->getAttribute($related->getRelatedKeyName()))] = $row;
        }
        $nested = array_filter(self::of($form->form->fields), fn (Repeater|RelatedRecord $under): bool => $under instanceof Repeater);
        $kept = [];
        foreach (array_filter($items, is_array(...)) as $item) {
            $key = self::text($item[$related?->getRelatedKeyName() ?? (string) $form->key] ?? null);
            if (isset($left[$key])) {
                $kept[] = [$left[$key], array_filter(array_intersect_key($item, $nested), is_array(...))];
                unset($left[$key]);
            }
        }
        if ($related !== null) {
            return $left === [] ? $dropped : ['deleted' => [], 'unlinked' => [$related->getRelated()::class => count($left)]];
        }
        $left = $list->keepsDeleted() ? [] : $left;
        if ($left !== []) {
            $dropped['deleted'][$this->resourceOf($list)->model()] = count($left);
        }
        // A deletion takes what is under the record, and unlinks nothing that outlives it.
        $all = array_fill_keys(array_keys(array_filter($nested, fn (Repeater $under): bool => ! $under->isJoinTable)), []);
        foreach ([...$kept, ...array_map(fn (Model $row): array => [$row, $all], array_values($left))] as [$row, $lists]) {
            foreach ($lists as $name => $under) {
                foreach ($this->dropped($row, $nested[$name], $under) as $how => $counts) {
                    foreach ($counts as $model => $count) {
                        $dropped[$how][$model] = ($dropped[$how][$model] ?? 0) + $count;
                    }
                }
            }
        }

        return $dropped;
    }

    /**
     * @param  Repeater<*>  $list
     * @param  list<array<string, mixed>>  $items
     */
    private function write(Model $record, Repeater $list, array $items): ?SavedItems
    {
        [$resource, $form, $order] = [$this->resourceOf($list), $list->itemForms()[0], $list->order()];
        $rows = $this->rows($record, $list, isLocked: true);
        $left = array_combine(array_map(fn (Model $row): string => self::text($row->getKey()), $rows), $rows);
        $old = $new = $paired = [];
        foreach ($items as $index => $item) {
            $key = self::text($item[(string) $form->key] ?? null);
            // A key that isn't one of the record's own names no record at all.
            $paired[$index] = $left[$key] ?? null;
            unset($left[$key]);
        }
        // An item may take a value of a deleted one that the database keeps unique.
        foreach ($left as $key => $row) {
            $old[$key] = $list->keepsDeleted() ? SavedItem::kept(RecordKey::of($row->getKey()), $row) : $this->delete($resource, $list, $row);
        }
        $mayCreate = false;
        foreach ($items as $index => $item) {
            $row = $paired[$index];
            [$columns, $lists] = $this->split($form, $item);
            if ($order !== null) {
                $columns[$order] = $index + 1;
            }
            // The policy's create gets the model's class alone, so it says the same of every item.
            if ($row === null && ! $mayCreate) {
                $this->access->authorize($resource, 'create');
                $mayCreate = true;
            }
            $new[] = $saved = $this->saveRow($resource, $list, $record, $row, $columns, $lists);
            if ($row !== null) {
                $old[self::text($row->getKey())] = $saved;
            }
        }
        $record->unsetRelation((string) $list->relation?->relation());
        // The rows came in the form's order, which a list without an order column reads by key.
        $old = array_values(array_filter(array_map(fn (Model $row): ?SavedItem => $old[self::text($row->getKey())] ?? null, $rows)));
        if ($order === null || $left !== [] && $list->keepsDeleted()) {
            $new = [...array_filter($old, fn (SavedItem $item): bool => $item->after !== null), ...array_filter($new, fn (SavedItem $item): bool => $item->before === null)];
        }
        if ($order !== null) {
            $placeOf = fn (SavedItem $item): array => [$item->after?->getAttribute($order), $item->after?->getKey()];
            usort($new, fn (SavedItem $one, SavedItem $other): int => $placeOf($one) <=> $placeOf($other));
        }

        return array_any([...$old, ...$new], fn (SavedItem $item): bool => $item->hasChanged()) ? new SavedItems($old, $new) : null;
    }

    /**
     * @param  resource<Model>  $resource
     * @param  Repeater<*>|RelatedRecord  $list
     * @param  array<string, mixed>  $columns
     */
    private function create(Resource $resource, Repeater|RelatedRecord $list, Model $record, array $columns): Model
    {
        $relation = self::relation($record, $list);
        // The relation's own key comes last, whatever a field of the item writes.
        $row = ($relation instanceof BelongsTo ? $relation->getQuery()->make() : $relation->make())->forceFill([...$columns, ...($relation instanceof HasOneOrMany ? [$relation->getForeignKeyName() => $relation->getParentKey()] : [])]);
        $this->tenant->fill($resource, $row);
        $row->saveOrFail();
        $this->tenant->attach($resource, $row);
        $this->run($list, 'afterCreate', $row);
        $this->tenant->check($resource, $row);

        return $row;
    }

    /**
     * @param  resource<Model>  $resource
     * @param  Repeater<*>|RelatedRecord  $list
     * @param  array<string, mixed>  $columns
     */
    private function update(Resource $resource, Repeater|RelatedRecord $list, Model $row, array $columns): bool
    {
        $changed = (clone $row)->forceFill($columns);
        if (! $changed->isDirty()) {
            return false;
        }
        // The policy reads the record as it is, before the change.
        $this->access->authorize($resource, 'update', $row);
        $this->access->refuseLocked($resource, $row);
        $row->forceFill($columns)->saveOrFail();
        $this->run($list, 'afterSave', $row);
        $this->tenant->check($resource, $row);

        return true;
    }

    /**
     * @param  resource<Model>  $resource
     * @param  Repeater<*>  $list
     */
    private function delete(Resource $resource, Repeater $list, Model $row): SavedItem
    {
        $this->access->authorize($resource, 'delete', $row);
        $lists = [];
        foreach (self::of($list->itemForms()[0]->form->fields) as $name => $nested) {
            if (! $nested instanceof Repeater || $nested->isJoinTable) {
                continue;
            }
            $under = array_map(
                fn (Model $one): SavedItem => $nested->keepsDeleted() ? throw new AuthorizationException : $this->delete($this->resourceOf($nested), $nested, $one),
                $this->rows($row, $nested, isLocked: true),
            );
            if ($under !== []) {
                $lists[$name] = new SavedItems($under, []);
            }
        }
        $this->run($list, 'beforeDelete', $row);
        if ($row->delete() !== true) {
            throw new ConflictHttpException(Catalog::current()->message('resources.failed'));
        }
        $this->run($list, 'afterDelete', $row);

        return new SavedItem(RecordKey::of($row->getKey()), $row, null, $lists);
    }

    /**
     * Laravel writes only the columns that an item brings, so one that the user may not write keeps its value.
     *
     * @param  Repeater<*>  $list
     * @param  list<array<string, mixed>>  $items
     */
    private function sync(Model $record, Repeater $list, array $items): ?SavedItems
    {
        $relation = $this->joinTable($record, $list);
        $name = $relation->getRelatedKeyName();
        $rows = [];
        foreach ($items as $item) {
            $rows[self::text($item[$name] ?? null)] = array_diff_key($item, [$name => true]);
        }
        $old = $new = [];
        foreach ($this->rows($record, $list) as $row) {
            $held = RecordKey::of($row->getAttribute($name));
            $key = (string) $held;
            $after = isset($rows[$key]) ? (clone $row)->forceFill($rows[$key]) : null;
            $old[$key] = $after?->isDirty() === false ? SavedItem::kept($held, $row) : new SavedItem($held, $row, $after);
        }
        foreach (array_diff_key($rows, $old) as $key => $columns) {
            $key = self::relatedKey($relation, $key);
            $new[] = new SavedItem($key, null, $relation->newPivot([...$columns, $name => $key]));
        }
        if ($new === [] && ! array_any($old, fn (SavedItem $item): bool => $item->hasChanged())) {
            return null;
        }
        $relation->sync($rows);
        $record->unsetRelation((string) $list->relation?->relation());

        return new SavedItems(array_values($old), [...array_values(array_filter($old, fn (SavedItem $item): bool => $item->after !== null)), ...$new]);
    }

    /**
     * @param  array<string, mixed>  $item
     * @return array{array<string, mixed>, array<string, list<array<string, mixed>>>} The values of the record's columns, and the items of its own lists.
     */
    private function split(ItemForm $form, array $item): array
    {
        $names = array_map(fn (Field $field): string => $field->name(), array_filter($form->form->fields, fn (Field $field): bool => $field->isInput()));
        $item = array_diff_key($item, array_flip([...$names, (string) $form->key]));
        /** @var array<string, list<array<string, mixed>>> $lists */
        $lists = array_intersect_key($item, self::of($form->form->fields));

        return [array_diff_key($item, $lists), $lists];
    }

    /** @param Repeater<*>|RelatedRecord $list */
    private function run(Repeater|RelatedRecord $list, string $hook, Model $row): void
    {
        $hook = $list instanceof Repeater ? $list->hooks[$hook] ?? null : null;
        if ($hook !== null) {
            $hook($row);
        }
    }

    /**
     * The resource whose policy decides the writes of the related records.
     *
     * @param  Repeater<*>|RelatedRecord  $list
     * @return resource<Model>
     */
    public function resourceOf(Repeater|RelatedRecord $list): Resource
    {
        $model = $list->itemForms()[0]->class;

        return (is_a($model, Model::class, true) ? $this->resources->ofModel($model) : null)
            ?? throw new LogicException("[{$list->name()}] writes records of {$model}, which no resource of the panel lists.");
    }

    /**
     * @param  Repeater<*>|RelatedRecord  $list
     * @return HasOneOrMany<Model, Model, *>|BelongsTo<Model, Model>
     */
    private static function relation(Model $record, Repeater|RelatedRecord $list): HasOneOrMany|BelongsTo
    {
        $relation = $record->{(string) $list->relation?->relation()}();
        assert($relation instanceof HasOneOrMany || $relation instanceof BelongsTo);

        return $relation;
    }

    /**
     * @param  Repeater<*>  $list
     * @return BelongsToMany<Model, Model>
     */
    private function joinTable(Model $record, Repeater $list): BelongsToMany
    {
        $relation = $record->{(string) $list->relation?->relation()}();
        assert($relation instanceof BelongsToMany);

        return $relation;
    }

    /**
     * A key of the join table as the wire holds the related record's own. PHP makes an integer of a numeric text that is
     * an array's key.
     *
     * @param  BelongsToMany<Model, Model>  $relation
     */
    private static function relatedKey(BelongsToMany $relation, mixed $key): int|string
    {
        $related = $relation->getRelated();
        if ($relation->getRelatedKeyName() !== $related->getKeyName()) {
            return RecordKey::of($key);
        }

        return in_array($related->getKeyType(), ['int', 'integer'], true) ? RecordKey::of((int) self::text($key)) : self::text($key);
    }

    /**
     * The values of an event, without the passwords of the form and what the items' models hide.
     *
     * @param  Repeater<*>|RelatedRecord  $list
     * @param  array<array-key, mixed>  $items
     * @return array<array-key, mixed>
     */
    public static function told(Repeater|RelatedRecord $list, array $items): array
    {
        return $list->map($items, function (array $values, ItemForm $form): array {
            $hidden = is_a($form->class, Model::class, true) ? (new ($form->class))->getHidden() : [];
            $values = array_diff_key($values, array_flip($hidden));
            foreach ($form->form->fields as $field) {
                $name = $field->name();
                if ($field->isWriteOnly()) {
                    unset($values[$name]);
                } elseif (is_array($values[$name] ?? null) && ($field instanceof RelatedRecord || $field instanceof Repeater && ! $field->isJson())) {
                    $values[$name] = self::told($field, $values[$name]);
                } elseif ($field instanceof ListField && isset($values[$name])) {
                    $values[$name] = ActivityRecorder::withoutSecrets($field, $values[$name]);
                }
            }

            return $values;
        });
    }

    public static function text(mixed $key): string
    {
        return is_scalar($key) ? (string) $key : '';
    }
}
