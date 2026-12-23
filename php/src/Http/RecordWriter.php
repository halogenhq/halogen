<?php

declare(strict_types=1);

namespace Halogen\Http;

use DateTimeInterface;
use Halogen\Action\ReplicateAction;
use Halogen\Eloquent\Conditions;
use Halogen\Events\RecordCreated;
use Halogen\Events\RecordDeleted;
use Halogen\Events\RecordUpdated;
use Halogen\Files\FileSaves;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\PanelDefinition;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Conflict;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Support\RecordKey;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\QueryException;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Auth;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/**
 * Writes a record in a transaction, on the row as it is by then: another request may have moved it out of the user's
 * reach, or changed what the policy decides by.
 *
 * @internal
 */
final readonly class RecordWriter
{
    public function __construct(
        private PanelDefinition $panel,
        private ResourceAccess $access,
        private RecordForm $form,
        private RecordValues $values,
        private TenantOwnership $tenant,
        private FileSaves $files,
        private RelatedItems $items,
    ) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $attributes
     * @param  ?Form  $form  The form that took them, where it isn't the resource's own.
     */
    public function create(Resource $resource, array $attributes, ?Form $form = null): Model
    {
        $record = $resource instanceof ManagedResource ? $resource->newRecord() : new ($resource->model());
        $linked = $record->getConnection()->transaction(function () use ($resource, $record, $attributes, $form): array {
            if ($resource instanceof ManagedResource) {
                $this->hold($resource);
                $this->access->authorizeSave($resource, null);
            }
            $attributes = $this->files->store($resource, ($form ?? $resource->resolveForm())->fields, $record, $attributes);
            [$columns, $links, $lists] = $this->split($resource, $resource->mutateBeforeCreate($attributes));
            $this->items->authorizeNew($resource, [...$columns, ...$lists]);
            [$keys] = $this->precede($resource, $record, $lists);
            $record->forceFill([...$columns, ...$keys, ...($resource instanceof ManagedResource ? $resource->foreignKey() : [])]);
            $this->tenant->fill($resource, $record);
            $resource->beforeCreate($record);
            $record->saveOrFail();
            $this->tenant->attach($resource, $record);
            if ($resource instanceof ManagedResource) {
                $resource->join()?->attach($record);
            }
            $this->link($resource, $record, $links);
            $this->relate($resource, $record, $lists);
            $resource->afterCreate($record);
            $this->tenant->check($resource, $record);

            return [...$links, ...self::toldOf($resource, $lists)];
        });
        event(new RecordCreated($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id(), self::told($record, [...$record->getAttributes(), ...$linked])));

        return $record;
    }

    /**
     * Creates a record from what another holds of the create form, which validates it as it would the user's.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Model  $source  The locked row.
     */
    public function replicate(Resource $resource, Model $source, ReplicateAction $action): Model
    {
        // A value that the user doesn't see on the record would show on their copy, and a file or a related record is one record's.
        $copied = array_values(array_filter($this->form->fields($resource, $source), fn (Field $field): bool => ! $field->isWriteOnly() && ! ($field instanceof ListField && ! $field->isJson())
            && $field->writesOn(Operation::Create) && ! in_array($field->name(), $action->excluded, true)));
        $values = FileSaves::withoutFiles($copied, $this->values->fields($source, $copied));
        $fields = array_values(array_filter($this->form->fields($resource, null), fn (Field $field): bool => ! $field instanceof RelatedRecord));
        if ($action->mutate !== null) {
            $values = (array) ($action->mutate)($values, $source);
            // The host's closure answers with the dates of the record, and the form checks what a browser sends.
            foreach ($fields as $field) {
                $value = $values[$field->name()] ?? null;
                if ($value instanceof DateTimeInterface) {
                    $values[$field->name()] = $field->fill($value, $source);
                }
            }
        }

        return $this->create($resource, [...$this->form->input($resource, $fields, $values), ...$this->shared($resource, $source, $action)]);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<mixed>  $sent  The form's values, with the record's version.
     * @param  ?CellWrite  $cell  The cell of the list that writes them, in place of the form.
     *
     * @throws StaleRecord
     */
    public function update(Resource $resource, Model $found, array $sent, ?CellWrite $cell = null): Model
    {
        /** @var array{Model, array<string, mixed>} $saved */
        $saved = $found->getConnection()->transaction(function () use ($resource, $found, $sent, $cell): array {
            $record = $this->lock($resource, $found);
            $this->access->authorizeSave($resource, $record);
            $values = $sent;
            $seen = [];
            if ($cell !== null) {
                [$values, $seen] = [$cell->values($sent), $this->form->fields($resource, $record)];
                $cell->authorize($record, $seen, $values);
            }
            $this->refuseOvertaken($resource, $record, $values);
            $attributes = $this->form->validate($values, $resource, $record);
            $this->refuseStale($resource, $record, $sent['version'] ?? null);
            $cell?->refuse($record, $attributes);
            $attributes = $this->files->store($resource, $resource->resolveForm()->fields, $record, $attributes);
            [$columns, $links, $lists] = $this->split($resource, $resource->mutateBeforeSave($record, $attributes));
            [$keys, $related] = $this->precede($resource, $record, $lists);
            $record->forceFill([...$columns, ...$keys]);
            $cell?->check($record, $seen);
            $resource->beforeSave($record);
            $version = $resource->resolveVersion()?->name();
            if ($version !== null) {
                $record->setAttribute($version, RecordVersion::count($record, $version) + 1);
            }
            $record->saveOrFail();
            $changes = [...$record->getChanges(), ...$this->link($resource, $record, $links), ...self::toldOf($resource, [...$related, ...$this->relate($resource, $record, $lists)])];
            if ($version !== null) {
                unset($changes[$version]);
            }
            $resource->afterSave($record);
            $this->tenant->check($resource, $record);

            return [$record, $changes];
        });
        [$record, $changes] = $saved;
        // A save that counts writes a record with no change too.
        if (array_diff_key($changes, [(string) $record->getUpdatedAtColumn() => true]) !== []) {
            event(new RecordUpdated($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id(), self::told($record, $changes)));
        }

        return $record;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function delete(Resource $resource, Model $found): void
    {
        try {
            $record = $found->getConnection()->transaction(function () use ($resource, $found): Model {
                $record = $this->lock($resource, $found);
                $this->access->authorize($resource, 'delete', $record);
                $this->files->delete($resource, $record);
                $resource->beforeDelete($record);
                if ($record->delete() !== true) {
                    throw new ConflictHttpException(Catalog::current()->message('resources.failed'));
                }
                $resource->afterDelete($record);

                return $record;
            });
        } catch (QueryException $refused) {
            // SQLSTATE's class of a constraint, which on a delete is another record's foreign key.
            throw str_starts_with((string) $refused->getCode(), '23')
                ? new ConflictHttpException(Catalog::current()->message('resources.in_use'), $refused)
                : $refused;
        }
        event(new RecordDeleted($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id()));
    }

    /**
     * Writes the position of each record of the list, whose keys come in their new order. False where the list holds others
     * than the browser saw.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $keys  Distinct route keys.
     */
    public function reorder(Resource $resource, string $column, array $keys, bool $isDescending): bool
    {
        /** @var list<array{Model, mixed}>|null $placed */
        $placed = $resource->scopedQuery()->getConnection()->transaction(function () use ($resource, $column, $keys, $isDescending): ?array {
            $query = $resource->scopedQuery();
            $name = $query->getModel()->getRouteKeyName();
            abort_unless(array_all($keys, fn (string $key): bool => Conditions::takesKey($query->getModel(), $name, $key)), 404);
            $found = $query->whereIn($query->qualifyColumn($name), $keys)->lockForUpdate()->get()->keyBy(fn (Model $record): string => (string) RecordKey::of($record->getRouteKey()));
            abort_unless($found->count() === count($keys), 404);
            if ($resource->scopedQuery()->toBase()->getCountForPagination() !== count($keys)) {
                return null;
            }
            $records = array_map(fn (string $key): Model => $found->get($key) ?? abort(404), $keys);
            $resource->beforeReorder($records);
            $placed = [];
            foreach ($records as $at => $record) {
                $position = $isDescending ? count($keys) - $at : $at + 1;
                $held = $record->getAttribute($column);
                if ($held !== $position) {
                    // The order is the list's, and no edit of the record: no model event runs and no time moves.
                    $record->newQueryWithoutScopes()->toBase()->where($record->getKeyName(), $record->getKey())->update([$column => $position]);
                    $record->setAttribute($column, $position);
                    $record->syncOriginalAttribute($column);
                    $placed[] = [$record, $position];
                }
            }
            $resource->afterReorder($records);

            return $placed;
        });
        foreach ($placed ?? [] as [$record, $position]) {
            event(new RecordUpdated($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id(), self::told($record, [$column => $position])));
        }

        return $placed !== null;
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function lock(Resource $resource, Model $found): Model
    {
        $this->hold($resource);

        return $resource->scopedQuery()->whereKey($found->getKey())->lockForUpdate()->firstOrFail();
    }

    /**
     * Locks the owner of related records before a write of one, and asks for it again. Any other resource has none.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function hold(Resource $resource): void
    {
        if ($resource instanceof ManagedResource) {
            $owner = $this->lock($resource->holder, $resource->owner);
            $this->access->authorize($resource->holder, $resource->ability, $owner);
            abort_unless($resource->registered->manager->isVisible($owner), 404);
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function refuseStale(Resource $resource, Model $record, mixed $sent): void
    {
        $current = RecordVersion::of($resource, $record);
        if ($sent === null || is_scalar($sent) && hash_equals((string) $current, (string) $sent)) {
            return;
        }

        throw $this->conflict($resource, $record);
    }

    /**
     * Refuses the values of a related record that another save put another in the place of, before any rule reads them.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<mixed>  $values
     *
     * @throws StaleRecord
     */
    private function refuseOvertaken(Resource $resource, Model $record, array $values): void
    {
        foreach ($this->form->fields($resource, $record) as $field) {
            $key = $field instanceof RelatedRecord && $field->manager === null && $field->writesOn(Operation::Edit) ? $field->itemForms()[0]->key : null;
            $sent = $key === null ? null : Arr::get($values, "{$field->name()}.{$key}");
            if ($field instanceof RelatedRecord && is_scalar($sent) && (string) $sent !== RelatedItems::text($this->items->one($record, $field, isLocked: true)?->getKey())) {
                throw $this->conflict($resource, $record);
            }
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function conflict(Resource $resource, Model $record): StaleRecord
    {
        return new StaleRecord(new Conflict(new Map($this->values->encoded($record, $this->form->fields($resource, $record))), RecordVersion::of($resource, $record)));
    }

    /**
     * The values of the record's columns, the keys that each many-to-many field links and the items of each list of related
     * records. An input that no record holds is in none.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $attributes
     * @return array{array<string, mixed>, array<string, list<string>>, array<string, array<array-key, mixed>>}
     */
    private function split(Resource $resource, array $attributes): array
    {
        $attributes = array_diff_key($attributes, array_flip($this->form->inputs($resource)));
        $links = array_intersect_key($attributes, Links::of($resource->resolveForm()->fields));
        $lists = array_intersect_key($attributes, RelatedItems::of($resource->resolveForm()->fields));

        return [array_diff_key($attributes, $links, $lists), array_map(fn (mixed $keys): array => RelatedRecords::keys($keys) ?? [], $links), array_filter($lists, is_array(...))];
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, array<array-key, mixed>>  $lists
     * @return array<string, array<array-key, mixed>> Those that changed.
     */
    private function relate(Resource $resource, Model $record, array $lists): array
    {
        $changed = [];
        foreach (RelatedItems::of($resource->resolveForm()->fields) as $name => $field) {
            $items = $lists[$name] ?? null;
            if ($items === null) {
                continue;
            }
            if ($field instanceof RelatedRecord) {
                /** @var array<string, mixed> $items */
                if (! $field->isBelongsTo() && $this->items->saveOne($record, $field, $items) !== null) {
                    $changed[$name] = $items;
                }

                continue;
            }
            /** @var list<array<string, mixed>> $items */
            if ($this->items->save($record, $field, $items)) {
                $changed[$name] = $items;
            }
        }

        return $changed;
    }

    /**
     * Writes the related records whose keys the record holds.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, array<array-key, mixed>>  $lists
     * @return array{array<string, mixed>, array<string, array<array-key, mixed>>} The keys of those that it created, and the values of those that changed.
     */
    private function precede(Resource $resource, Model $record, array $lists): array
    {
        $keys = $changed = [];
        foreach (RelatedItems::of($resource->resolveForm()->fields) as $name => $field) {
            if ($field instanceof RelatedRecord && $field->isBelongsTo() && isset($lists[$name])) {
                /** @var array<string, mixed> $item */
                $item = $lists[$name];
                $created = $this->items->saveOne($record, $field, $item);
                if ($created !== null) {
                    [$keys, $changed[$name]] = [[...$keys, ...$created], $item];
                }
            }
        }

        return [$keys, $changed];
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, array<array-key, mixed>>  $lists
     * @return array<string, array<array-key, mixed>>
     */
    private static function toldOf(Resource $resource, array $lists): array
    {
        $declared = RelatedItems::of($resource->resolveForm()->fields);

        return Arr::map($lists, fn (array $items, string $name): array => RelatedItems::told($declared[$name], $items));
    }

    /**
     * The keys of the related records that the form edits with the record. Its copy shares them, also those out of the
     * user's reach, whose layout the copy hides from them as the record does.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, mixed>
     */
    private function shared(Resource $resource, Model $source, ReplicateAction $action): array
    {
        $keys = [];
        foreach (RelatedItems::of($resource->resolveForm()->fields) as $field) {
            if ($field instanceof RelatedRecord && $field->isBelongsTo() && ! in_array($field->name(), $action->excluded, true)) {
                $key = $field->foreignKey();
                $keys[$key] = $source->getAttribute($key);
            }
        }

        return $keys;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, list<string>>  $links
     * @return array<string, list<string>> Those that changed.
     */
    private function link(Resource $resource, Model $record, array $links): array
    {
        $declared = Links::of($resource->resolveForm()->fields);

        return array_filter($links, fn (array $keys, string $name): bool => Links::sync($record, $declared[$name], $keys), ARRAY_FILTER_USE_BOTH);
    }

    /**
     * What a listener may log.
     *
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    public static function told(Model $record, array $attributes): array
    {
        return array_diff_key($attributes, array_flip($record->getHidden()));
    }
}
