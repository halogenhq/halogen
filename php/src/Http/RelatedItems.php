<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Form\ItemForm;
use Halogen\Form\Repeater;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Support\Arrayable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\HasMany;
use LogicException;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/**
 * The related records and the rows of a join table that a form's repeaters edit as items.
 *
 * @internal
 */
final readonly class RelatedItems
{
    public function __construct(private PanelResources $resources, private ResourceAccess $access, private TenantOwnership $tenant) {}

    /**
     * The repeaters whose items no column of the record holds, by name.
     *
     * @param  list<Field>  $fields
     * @return array<string, Repeater<*>>
     */
    public static function of(array $fields): array
    {
        $lists = array_filter($fields, fn (Field $field): bool => $field instanceof Repeater && ! $field->isJson());

        return array_combine(array_map(fn (Repeater $list): string => $list->name(), $lists), $lists);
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
            if ($field instanceof Repeater && ! $field->isJson()) {
                $values[$field->name()] = array_map(fn (Model $row): array => $this->stored($row, $field->itemForms()[0]->form->fields), $this->rows($record, $field));

                continue;
            }
            $value = $field->isInput() ? null : $record->getAttribute($field->name());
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
     * @param  Repeater<*>  $list
     * @return list<Model>
     */
    public function rows(Model $record, Repeater $list, bool $isLocked = false): array
    {
        if (! $record->exists) {
            return [];
        }
        if ($list->isJoinTable) {
            $relation = $this->joinTable($record, $list);
            $related = $relation->orderBy($relation->getQualifiedRelatedKeyName())->get();

            return array_values($related->map(function (Model $one) use ($relation): Model {
                $row = $one->getRelation($relation->getPivotAccessor());
                assert($row instanceof Model);

                // The item names its related record by the record's own key.
                $row->setAttribute($relation->getRelatedKeyName(), $one->getAttribute($relation->getRelatedKeyName()));

                return $row->syncOriginal();
            })->all());
        }
        $relation = $this->hasMany($record, $list);
        $query = $this->resourceOf($list)->scopedQuery();
        $key = $query->getModel()->getQualifiedKeyName();
        // A record that the user can't reach is no item, and no save deletes it.
        $query->whereIn($key, $relation->getQuery()->select($key)->toBase());
        if ($list->order() !== null) {
            $query->orderBy($query->qualifyColumn($list->order()));
        }

        return array_values($query->orderBy($key)->when($isLocked, fn ($query) => $query->lockForUpdate())->get()->all());
    }

    /**
     * Makes the related records what the items say. Call it in the transaction of the record's own write, once it is saved.
     *
     * @param  Repeater<*>  $list
     * @param  list<array<string, mixed>>  $items
     * @return bool Whether it changed any.
     *
     * @throws AuthorizationException
     */
    public function save(Model $record, Repeater $list, array $items): bool
    {
        return $list->isJoinTable ? $this->sync($record, $list, $items) : $this->write($record, $list, $items);
    }

    /**
     * @param  Repeater<*>  $list
     * @param  list<array<string, mixed>>  $items
     */
    private function write(Model $record, Repeater $list, array $items): bool
    {
        [$resource, $form, $order] = [$this->resourceOf($list), $list->itemForms()[0], $list->order()];
        $rows = $this->rows($record, $list, isLocked: true);
        $left = array_combine(array_map(fn (Model $row): string => self::text($row->getKey()), $rows), $rows);
        $hasChanged = false;
        foreach ($items as $index => $item) {
            $key = self::text($item[(string) $form->key] ?? null);
            // A key that isn't one of the record's own names no record at all.
            $row = $left[$key] ?? null;
            unset($left[$key]);
            [$columns, $lists] = $this->split($form, $item);
            if ($order !== null) {
                $columns[$order] = $index + 1;
            }
            if ($row === null) {
                $row = $this->create($resource, $list, $record, $columns);
                $hasChanged = true;
            } else {
                $hasChanged = $this->update($resource, $list, $row, $columns) || $hasChanged;
            }
            foreach ($lists as $name => $nested) {
                $hasChanged = $this->save($row, self::of($form->form->fields)[$name], $nested) || $hasChanged;
            }
        }
        foreach ($list->keepsDeleted() ? [] : $left as $row) {
            $this->delete($resource, $list, $row);
            $hasChanged = true;
        }
        $record->unsetRelation((string) $list->relation?->relation());

        return $hasChanged;
    }

    /**
     * @param  resource<Model>  $resource
     * @param  Repeater<*>  $list
     * @param  array<string, mixed>  $columns
     */
    private function create(Resource $resource, Repeater $list, Model $record, array $columns): Model
    {
        $this->access->authorize($resource, 'create');
        $relation = $this->hasMany($record, $list);
        // The relation's own key comes last, whatever a field of the item writes.
        $row = $relation->make()->forceFill([...$columns, $relation->getForeignKeyName() => $relation->getParentKey()]);
        $this->tenant->fill($resource, $row);
        $row->saveOrFail();
        $this->tenant->attach($resource, $row);
        $this->run($list, 'afterCreate', $row);
        $this->tenant->check($resource, $row);

        return $row;
    }

    /**
     * @param  resource<Model>  $resource
     * @param  Repeater<*>  $list
     * @param  array<string, mixed>  $columns
     */
    private function update(Resource $resource, Repeater $list, Model $row, array $columns): bool
    {
        $changed = (clone $row)->forceFill($columns);
        if (! $changed->isDirty()) {
            return false;
        }
        // The policy reads the record as it is, before the change.
        $this->access->authorize($resource, 'update', $row);
        $row->forceFill($columns)->saveOrFail();
        $this->run($list, 'afterSave', $row);
        $this->tenant->check($resource, $row);

        return true;
    }

    /**
     * @param  resource<Model>  $resource
     * @param  Repeater<*>  $list
     */
    private function delete(Resource $resource, Repeater $list, Model $row): void
    {
        $this->access->authorize($resource, 'delete', $row);
        foreach (self::of($list->itemForms()[0]->form->fields) as $nested) {
            foreach ($nested->isJoinTable ? [] : $this->rows($row, $nested, isLocked: true) as $under) {
                $nested->keepsDeleted() ? throw new AuthorizationException : $this->delete($this->resourceOf($nested), $nested, $under);
            }
        }
        $this->run($list, 'beforeDelete', $row);
        if ($row->delete() !== true) {
            throw new ConflictHttpException(Catalog::current()->message('resources.failed'));
        }
        $this->run($list, 'afterDelete', $row);
    }

    /**
     * Laravel writes only the columns that an item brings, so one that the user may not write keeps its value.
     *
     * @param  Repeater<*>  $list
     * @param  list<array<string, mixed>>  $items
     */
    private function sync(Model $record, Repeater $list, array $items): bool
    {
        $relation = $this->joinTable($record, $list);
        $name = $relation->getRelatedKeyName();
        $rows = [];
        foreach ($items as $item) {
            $rows[self::text($item[$name] ?? null)] = array_diff_key($item, [$name => true]);
        }
        $changes = $relation->sync($rows);
        $record->unsetRelation((string) $list->relation?->relation());

        return array_filter($changes) !== [];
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

    /** @param Repeater<*> $list */
    private function run(Repeater $list, string $hook, Model $row): void
    {
        $hook = $list->hooks[$hook] ?? null;
        if ($hook !== null) {
            $hook($row);
        }
    }

    /**
     * The resource whose policy decides the writes of the related records.
     *
     * @param  Repeater<*>  $list
     * @return resource<Model>
     */
    public function resourceOf(Repeater $list): Resource
    {
        $model = $list->itemForms()[0]->class;

        return (is_a($model, Model::class, true) ? $this->resources->ofModel($model) : null)
            ?? throw new LogicException("The repeater [{$list->name()}] writes records of {$model}, which no resource of the panel lists.");
    }

    /**
     * @param  Repeater<*>  $list
     * @return HasMany<Model, Model>
     */
    private function hasMany(Model $record, Repeater $list): HasMany
    {
        $relation = $record->{(string) $list->relation?->relation()}();
        assert($relation instanceof HasMany);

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

        // The relation may name none of the columns that the items show.
        $names = array_map(fn (Field $field): string => $field->name(), $list->itemForms()[0]->form->fields);

        return $relation->withPivot(array_values(array_diff($names, [$relation->getRelatedKeyName()])));
    }

    private static function text(mixed $key): string
    {
        return is_scalar($key) ? (string) $key : '';
    }
}
