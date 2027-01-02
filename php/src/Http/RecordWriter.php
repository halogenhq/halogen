<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use DateTimeInterface;
use Halogen\Action\ReplicateAction;
use Halogen\ActivityLog\ActivityRecorder;
use Halogen\ActivityLog\LoggedEvent;
use Halogen\Eloquent\Conditions;
use Halogen\Eloquent\Sql;
use Halogen\Eloquent\Trash;
use Halogen\Events\RecordCreated;
use Halogen\Events\RecordDeleted;
use Halogen\Events\RecordUpdated;
use Halogen\Files\FileSaves;
use Halogen\Form\Field;
use Halogen\Form\FieldAt;
use Halogen\Form\Form;
use Halogen\Form\FormTree;
use Halogen\Form\ListField;
use Halogen\Form\RelatedRecord;
use Halogen\Form\Repeater;
use Halogen\Form\SaveButton;
use Halogen\I18n\Translations;
use Halogen\PanelDefinition;
use Halogen\RelatedValues\Change;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Conflict;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Stores\StaleSave;
use Halogen\Stores\StoredRecord;
use Halogen\Support\Dispatch;
use Halogen\Support\RecordKey;
use Halogen\Table\Tree;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\QueryException;
use Illuminate\Database\UniqueConstraintViolationException;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Auth;
use Illuminate\Validation\ValidationException;
use LogicException;
use SensitiveParameter;
use SortDirection;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/**
 * Writes a record in a transaction, on the row as it is by then: another request may have moved it out of the user's
 * reach, or changed what the policy decides by.
 *
 * @internal
 */
#[Scoped]
final readonly class RecordWriter
{
    public function __construct(
        private PanelDefinition $panel,
        private ResourceAccess $access,
        private RecordForm $form,
        private RecordValues $values,
        private TenantOwnership $tenant,
        private FileSaves $files,
        private ActivityRecorder $log,
        private RelatedItems $items,
        private RelatedFields $related,
        private CurrentTenant $current,
    ) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Closure(): array<string, mixed>  $validate  Checks the form and answers what it takes.
     * @param  ?Form  $form  The form that took them, where it isn't the resource's own.
     * @param  (Closure(Model, array<string, mixed>): Model)|null  $write  The button's own write, in place of the resource's.
     * @param  (Closure(Model): void)|null  $beside  Writes what else a copy takes of its source.
     */
    public function create(Resource $resource, Closure $validate, ?Form $form = null, ?Closure $write = null, ?Closure $beside = null): Model
    {
        $attributes = $validate();
        $record = $resource instanceof ManagedResource ? $resource->newRecord() : new ($resource->model());
        [$record, $linked] = $this->attempt($resource, $record, $validate, function () use ($resource, $record, $attributes, $form, $write, $beside): array {
            $this->hold($resource);
            if ($resource instanceof ManagedResource) {
                $this->access->authorizeSave($resource, null);
            }
            $attributes = $this->files->store($resource, ($form ?? $resource->resolveForm())->fields, $record, $attributes);
            $attributes = $resource->mutateBeforeCreate($attributes);
            [$columns, $links, $lists] = $this->split($resource, $attributes);
            $this->items->authorizeNew($resource, [...$columns, ...$lists]);
            [$keys, $preceding] = $this->precede($resource, $record, $lists);
            $columns = Translations::current()->write($record, [...$resource->resolveForm()->fields, ...$form->fields ?? []], $columns);
            $record->forceFill([...$columns, ...$keys, ...($resource instanceof ManagedResource ? $resource->foreignKey() : $resource->parentKey())]);
            $this->tenant->fill($resource, $record);
            $this->seat($resource, $record, $columns);
            $resource->beforeCreate($record);
            $inputs = $this->inputs($resource, $attributes);
            $record = $write === null ? $resource->createRecord($record, $inputs) : $write($record, $inputs);
            $record->exists || throw new LogicException('The create of '.$resource::class.' returned a record that it had not saved.');
            $this->tenant->attach($resource, $record);
            if ($resource instanceof ManagedResource) {
                $resource->join()?->syncWithoutDetaching($record);
            }
            $linked = $this->link($resource, $record, $links);
            $items = [...$preceding, ...$this->relate($resource, $record, $lists)];
            $related = $this->related->save($resource, $record, $attributes, $record->wasRecentlyCreated);
            $beside === null || $beside($record);
            $resource->afterCreate($record);
            $this->hand($resource, $record, $attributes);
            $this->tenant->check($resource, $record);
            // A record that createRecord() found was there before.
            if ($record->wasRecentlyCreated) {
                $this->log->write($resource, LoggedEvent::Created->value, null, $record, related: [...$linked, ...$related], items: $items);
            }

            return [$record, [...$links, ...self::toldOf($resource, $lists), ...self::newOf($related)]];
        });
        if ($record->wasRecentlyCreated) {
            Dispatch::event(new RecordCreated($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id(), self::told($record, [...$record->getAttributes(), ...$linked])));
        }

        return $record;
    }

    /**
     * The record as a save of the values would leave it, past what the resource makes of them. Nothing is saved.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $attributes
     */
    public function preview(Resource $resource, ?Model $found, array $attributes): Model
    {
        $record = $found === null ? new ($resource->model()) : clone $found;
        $attributes = $found === null ? $resource->mutateBeforeCreate($attributes) : $resource->mutateBeforeSave($record, $attributes);
        [$columns, , $lists] = $this->split($resource, $attributes);
        if ($found === null) {
            $this->items->authorizeNew($resource, [...$columns, ...$lists]);
        }

        return $record->forceFill(Translations::current()->write($record, $resource->resolveForm()->fields, $columns));
    }

    /**
     * Creates a record from what another holds of the create form, which validates it as it would the user's.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Model  $source  The locked row.
     */
    public function replicate(Resource $resource, Model $source, ReplicateAction $action): CopiedRecord
    {
        // A value that the user doesn't see on the record would show on their copy, and a file or a related record is one record's.
        $seen = $this->form->fields($resource, $source);
        $shown = array_filter($seen, fn (Field $field): bool => $field->writesOn(Operation::Create) && ! in_array($field->name(), $action->excluded, true));
        $lists = array_filter($seen, fn (Field $field): bool => $field instanceof Repeater && in_array($field->name(), $action->copied, true));
        $copied = [...array_filter($shown, fn (Field $field): bool => $field->related === null && ! $field->isWriteOnly() && ! ($field instanceof ListField && ! $field->isJson())), ...$lists];
        $left = [];
        $values = $this->items->copied($copied, FileSaves::withoutFiles($copied, $this->values->fields($source, $copied)), $left);
        $new = $this->form->fields($resource, null);
        $fields = array_values(array_filter($new, fn (Field $field): bool => ! $field instanceof RelatedRecord && $field->related === null));
        if ($action->mutate !== null) {
            /** @var array<string, mixed> $values */
            $values = ($action->mutate)($values, $source);
            // The host's closure answers with the dates of the record, and the form checks what a browser sends.
            $values = FormTree::map($fields, $values, fn (FieldAt $at): array => $at->value instanceof DateTimeInterface
                ? [$at->field->name() => $at->field->fill($at->value, $at->path === $at->field->name() || $at->field->isInput() ? $source : $at->field->column->holder())]
                : []);
        }

        $written = array_filter(RelatedFields::of($new), fn (Field $field): bool => $field->writesOn(Operation::Create));
        $related = array_keys(array_intersect_key(RelatedFields::of($shown), $written));

        return new CopiedRecord($this->create(
            $resource,
            fn (): array => [...$this->form->input($resource, $fields, $values), ...$this->shared($resource, $source, $action)],
            beside: fn (Model $copy) => $this->related->replicate($resource, $source, $copy, $related),
        ), array_values(array_unique($left)));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<mixed>  $sent  The form's values.
     * @param  (Closure(Model): (string|null))|null  $seen  The version that the save goes over, which it asks for once the user may write the locked row. Null to compare none.
     * @param  ?CellWrite  $cell  The cell of the list that writes them, in place of the form.
     * @param  list<string>  $imported  The fields that an import writes, which the page may only show.
     * @param  string|null  $restoredFrom  The entry of the activity log whose earlier values the request puts back.
     * @param  (Closure(Model, array<string, mixed>): mixed)|null  $write  The button's own write, in place of the resource's.
     * @param  bool  $isWhole  Whether the values are those of a whole form, which leaves no required field out.
     * @param  SaveButton|null  $button  The one beside the form's own save that sent them.
     *
     * @throws StaleRecord
     */
    public function update(Resource $resource, Model $found, array $sent, ?Closure $seen, ?CellWrite $cell = null, array $imported = [], ?string $restoredFrom = null, ?Closure $write = null, bool $isWhole = false, ?SaveButton $button = null): Model
    {
        /** @var array{Model, array<string, mixed>} $saved */
        $saved = $this->attempt($resource, $found, fn (): array => $this->form->validate($cell?->values($sent) ?? $sent, $resource, $found, imported: $imported, isWhole: $isWhole, button: $button), function () use ($resource, $found, $sent, $seen, $cell, $imported, $restoredFrom, $write, $isWhole, $button): array {
            $record = $this->lock($resource, $found);
            $before = $this->log->snapshot($resource, $record);
            $this->access->authorizeSave($resource, $record);
            $values = $sent;
            $fields = [];
            if ($cell !== null) {
                [$values, $fields] = [$cell->values($sent), $this->form->fields($resource, $record)];
                $cell->authorize($record, $fields, $values);
            }
            $read = fn (): array => $this->form->validate($values, $resource, $record, imported: $imported, isWhole: $isWhole, button: $button);
            $attributes = $invalid = null;
            if ($cell !== null) {
                // Whether the board takes a card depends on its value, and its refusal comes before the version's.
                try {
                    $cell->validate($fields, $values);
                    $attributes = $read();
                    $cell->refuse($record, $values, $attributes);
                } catch (ValidationException $invalid) {
                }
            }
            $overtaken = $seen === null ? null : $this->overtaken($resource, $record, $seen($record));
            if ($overtaken !== null) {
                throw $overtaken;
            }
            $this->refuseOvertaken($resource, $record, $values);
            if ($invalid !== null) {
                throw $invalid;
            }
            $attributes ??= $read();
            $attributes = $this->files->store($resource, $resource->resolveForm()->fields, $record, $attributes);
            $attributes = $resource->mutateBeforeSave($record, $attributes);
            [$columns, $links, $lists] = $this->split($resource, $attributes);
            [$keys, $preceding] = $this->precede($resource, $record, $lists);
            $stored = $record->getRawOriginal();
            $record->forceFill([...Translations::current()->write($record, $resource->resolveForm()->fields, $columns), ...$keys]);
            $cell?->check($record, $fields);
            $parent = $resource->resolveTable()->nesting()?->parent;
            // The tree's own move says where the record goes.
            if ($cell === null && $parent !== null && $record->isDirty($parent)) {
                $this->seat($resource, $record, $columns);
            }
            $resource->beforeSave($record);
            $version = $this->count($resource, $record);
            try {
                $inputs = $this->inputs($resource, $attributes);
                $write === null ? $resource->saveRecord($record, $inputs) : $write($record, $inputs);
            } catch (StaleSave $stale) {
                throw $this->conflict($resource, StoredRecord::of($stale->current));
            }
            if ($write !== null || $resource->replacesSave()) {
                // The host may have written past the model.
                $resource->recordStore() === null ? $record->refresh() : StoredRecord::reread($resource, $record);
            }
            $this->settle($resource, $record, $stored);
            $linked = $this->link($resource, $record, $links);
            $items = [...$preceding, ...$this->relate($resource, $record, $lists)];
            $changes = [...self::changesSince($record, $stored), ...array_intersect_key($links, $linked), ...self::toldOf($resource, array_intersect_key($lists, $items))];
            $related = $this->related->save($resource, $record, $attributes, false);
            $changes = [...$changes, ...self::newOf($related)];
            if ($version !== null) {
                unset($changes[$version]);
            }
            $resource->afterSave($record);
            $this->hand($resource, $record, $attributes);
            $this->tenant->check($resource, $record);
            // A save that counts writes a record with no change too.
            $changes = array_diff_key($changes, [(string) $record->getUpdatedAtColumn() => true]) === [] ? [] : $changes;
            if ($changes !== []) {
                $this->log->write($resource, ($restoredFrom === null ? LoggedEvent::Updated : LoggedEvent::ValuesRestored)->value, $before, $record, restoredFrom: $restoredFrom, related: [...$linked, ...$related], items: $items);
            }

            return [$record, $changes];
        });
        [$record, $changes] = $saved;
        if ($changes !== []) {
            Dispatch::event(new RecordUpdated($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id(), self::told($record, $changes)));
        }

        return $record;
    }

    /**
     * Puts a record whose model uses SoftDeletes in the trash, which still holds its files.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  string|null  $batch  The run that deletes it among others.
     * @param  (Closure(Model): bool)|null  $write  The button's own write, in place of the resource's.
     */
    public function delete(Resource $resource, Model $found, ?string $batch = null, ?Closure $write = null): Model
    {
        return $this->remove($resource, $found, $batch === null ? LoggedEvent::Deleted->value : 'delete', $batch, function (Model $record) use ($resource, $write): bool {
            $this->access->authorizeRemoval($resource, 'delete', $record);
            $this->files->delete($resource, $record);
            $resource->beforeDelete($record);
            $stored = $record->getRawOriginal();
            $isDeleted = $write === null ? $resource->deleteRecord($record) : $write($record);
            if ($isDeleted) {
                if ($record->exists && ! Trash::holds($record)) {
                    $this->reread($resource, $record, $stored);
                }
                $resource->afterDelete($record);
                $this->keep($resource, $record);
            }

            return $isDeleted;
        });
    }

    /**
     * Deletes a record of the trash for good.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function forceDelete(Resource $resource, Model $found, ?string $batch = null): Model
    {
        return $this->remove($resource, $found, 'force-delete', $batch, function (Model $record) use ($resource): bool {
            $this->access->authorizeRemoval($resource, 'force-delete', $record);
            $this->files->delete($resource, $record);
            $resource->beforeForceDelete($record);
            $isDeleted = $record->forceDelete() === true;
            if ($isDeleted) {
                $resource->afterForceDelete($record);
            }

            return $isDeleted;
        });
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function restore(Resource $resource, Model $found, ?string $batch = null): Model
    {
        [$record, $changes] = $this->attempt($resource, $found, null, function () use ($resource, $found, $batch): array {
            $record = $this->lock($resource, $found);
            $before = $this->log->snapshot($resource, $record);
            $this->access->authorizeRemoval($resource, 'restore', $record);
            $resource->beforeRestore($record);
            if (! Trash::restore($record)) {
                throw new ConflictHttpException(Catalog::current()->message('resources.failed'));
            }
            $changes = $record->getChanges();
            $resource->afterRestore($record);
            $this->tenant->check($resource, $record);
            $this->log->write($resource, 'restore', $before, $record, $batch);

            return [$record, $changes];
        });
        Dispatch::event(new RecordUpdated($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id(), self::told($record, $changes)));

        return $record;
    }

    /**
     * Runs a write in a transaction, and says what the database refused of it.
     *
     * @template TResult
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  (Closure(): array<string, mixed>)|null  $validate  Checks the form again once the write has rolled back. Its rules name the field of a value that another record took since they ran.
     * @param  Closure(): TResult  $write
     * @return TResult
     */
    private function attempt(Resource $resource, Model $record, ?Closure $validate, Closure $write): mixed
    {
        try {
            return StoredRecord::connection($resource, $record)->transaction($write);
        } catch (QueryException $refused) {
            $message = match (true) {
                // The values may be of another tenant's record, which the user knows nothing of.
                $refused instanceof UniqueConstraintViolationException => $this->current->get() === null ? 'resources.taken' : 'resources.refused',
                // SQLSTATE's codes of a text past its column's length and a number past its range.
                in_array((string) $refused->getCode(), ['22001', '22003'], true) => 'resources.too_long',
                // MariaDB's error for a row newer than the transaction's snapshot, be it one with the same value or the record itself.
                ($refused->errorInfo[1] ?? null) === 1020 => null,
                default => throw $refused,
            };
            $validate === null || $validate();

            throw $message === null ? $refused : new ConflictHttpException(Catalog::current()->message($message), $refused);
        }
    }

    /**
     * Puts a record that joins the list whose order the user sets last, or last under its parent in a tree, unless the save
     * says where.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $columns  What the save writes.
     */
    private function seat(Resource $resource, Model $record, array $columns): void
    {
        $table = $resource->resolveTable();
        $position = $table->position?->name();
        if ($position === null || isset($columns[$position])) {
            return;
        }
        $query = $resource->scopedQuery();
        $column = $query->qualifyColumn($position);
        $parent = $table->nesting()?->parent;
        if ($parent !== null) {
            $query->where($query->qualifyColumn($parent), $record->getAttribute($parent));
        }
        if ($table->defaultSort[0]->direction !== SortDirection::Descending) {
            $record->setAttribute($position, self::whole($query->max($column)) + 1);

            return;
        }
        // The last of a list that counts down has the lowest number, and none goes below 1.
        $lowest = self::whole($query->min($column) ?? 2);
        if ($lowest < 2) {
            $query->toBase()->increment($column, 2 - $lowest);
        }
        $record->setAttribute($position, max($lowest, 2) - 1);
    }

    private static function whole(mixed $position): int
    {
        return is_numeric($position) ? (int) $position : 0;
    }

    /**
     * Gives a record back what it held before a run, unless it changed since.
     *
     * @param  \Halogen\Resource<Model>  $resource
     *
     * @throws StaleRecord
     */
    public function undo(Resource $resource, Undo $undo): Model
    {
        $found = $resource->reachedQuery()->whereKey($undo->key)->firstOrFail();
        if ($undo->previous === null) {
            return $this->restore($resource, $found);
        }
        /** @var array{Model, array<string, mixed>} $saved */
        $saved = StoredRecord::connection($resource, $found)->transaction(function () use ($resource, $found, $undo): array {
            $record = $this->lock($resource, $found);
            $this->access->authorizeSave($resource, $record);
            $before = $this->log->snapshot($resource, $record);
            if (RecordVersion::isStale($resource, $record, $undo->version)) {
                throw $this->conflict($resource, $record);
            }
            // As the database held them, past the model's casts.
            $record->setRawAttributes([...$record->getAttributes(), ...$undo->previous]);
            $version = $this->count($resource, $record);
            $changes = $this->writeUndone($resource, $record);
            if ($version !== null) {
                unset($changes[$version]);
            }
            $this->tenant->check($resource, $record);
            $this->log->write($resource, LoggedEvent::Updated->value, $before, $record);

            return [$record, $changes];
        });
        [$record, $changes] = $saved;
        Dispatch::event(new RecordUpdated($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id(), self::told($record, $changes)));

        return $record;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<string, mixed> What changed.
     */
    private function writeUndone(Resource $resource, Model $record): array
    {
        $store = $resource->recordStore();
        if ($store === null) {
            $record->saveOrFail();

            return $record->getChanges();
        }
        $stored = $record->getRawOriginal();
        try {
            StoredRecord::save($store, $record, $resource->hasVersionCheck());
        } catch (StaleSave $stale) {
            throw $this->conflict($resource, StoredRecord::of($stale->current));
        }

        return self::changesSince($record, $stored);
    }

    /**
     * Refuses a write that gave the record to another tenant. One that deleted it leaves nothing to ask about.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function keep(Resource $resource, Model $record): void
    {
        if ($this->tenant->keepsToTenant($resource) && $record->newQueryWithoutScopes()->whereKey($record->getKey())->exists()) {
            $this->tenant->check($resource, $record);
        }
    }

    /**
     * What a delete of the host's own left of the record: nothing, or a row that is in the trash or still there. An edit form
     * that was open before would write back what the host took away, so a row that stays counts a version.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $stored  What the row held before.
     */
    private function reread(Resource $resource, Model $record, array $stored): void
    {
        if ($resource->recordStore() !== null) {
            $record->exists = StoredRecord::reread($resource, $record);

            return;
        }
        $kept = $record->newQueryWithoutScopes()->whereKey($record->getKey())->first();
        if ($kept === null) {
            $record->exists = false;

            return;
        }
        $record->setRawAttributes($kept->getAttributes(), sync: true);
        Trash::holds($record) || $this->settle($resource, $record, $stored);
    }

    /**
     * Counts a write of the host's own that didn't count itself.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $stored  What the row held before.
     */
    private function settle(Resource $resource, Model $record, array $stored): void
    {
        $version = $resource->resolveVersion()?->name();
        $before = $stored[$version] ?? null;
        if ($version !== null && RecordVersion::count($record, $version) <= (is_numeric($before) ? (int) $before : 0)) {
            $this->count($resource, $record);
            $record->saveOrFail();
        }
    }

    /**
     * The columns whose value differs from what the row held, as the model's casts compare them. `getChanges()` tells of the
     * last save alone.
     *
     * @param  array<string, mixed>  $stored
     * @return array<string, mixed>
     */
    private static function changesSince(Model $record, array $stored): array
    {
        return $record->newInstance()->setRawAttributes($stored, sync: true)->setRawAttributes($record->getAttributes())->getDirty();
    }

    /**
     * Counts a save, where the resource names a column that does.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return string|null The column.
     */
    private function count(Resource $resource, Model $record): ?string
    {
        $version = $resource->resolveVersion()?->name();
        if ($version !== null) {
            $record->setAttribute($version, RecordVersion::count($record, $version) + 1);
        }

        return $version;
    }

    /**
     * Runs what a page of a record saves on its locked row, once the user may still open and save the page.
     *
     * @template TResult
     *
     * @param  \Halogen\Resource<Model>  $resource  The record's.
     * @param  Closure(PageResource): TResult  $submit
     * @return TResult
     */
    public function submit(PageResource $page, Resource $resource, Model $found, Closure $submit): mixed
    {
        [$record, $changes, $result] = StoredRecord::connection($resource, $found)->transaction(function () use ($page, $resource, $found, $submit): array {
            $this->hold($resource);
            $record = $resource->scopedQuery()->whereKey($found->getKey())->lockForUpdate()->firstOrFail();
            $held = $page->under($record);
            $this->access->authorize($held, 'viewAny');
            $this->access->authorize($held, 'update');
            $before = $this->log->snapshot($resource, $record);
            $stored = $record->getRawOriginal();
            $result = $submit($held);
            $written = $record->getRawOriginal();
            $changes = array_filter($written, fn (mixed $value, string $name): bool => ! array_key_exists($name, $stored) || $stored[$name] !== $value, ARRAY_FILTER_USE_BOTH);
            if ($changes !== [] && $this->count($resource, $record) !== null) {
                $record->saveOrFail();
            }
            $this->tenant->check($resource, $record);
            $changes = array_diff_key($changes, [(string) $record->getUpdatedAtColumn() => true]) === [] ? [] : $changes;
            if ($changes !== []) {
                $this->log->write($resource, LoggedEvent::Updated->value, $before, $record);
            }

            return [$record, $changes, $result];
        });
        if ($changes !== []) {
            Dispatch::event(new RecordUpdated($this->panel->id, $resource::class, $record, Auth::id(), self::told($record, $changes)));
        }

        return $result;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  string  $event  What the activity log calls it.
     * @param  Closure(Model): bool  $delete  Runs on the locked row, and is false where a listener of the model stopped it.
     *                                        The log tells a row that it keeps as changed, not as deleted.
     */
    private function remove(Resource $resource, Model $found, string $event, ?string $batch, Closure $delete): Model
    {
        try {
            $record = StoredRecord::connection($resource, $found)->transaction(function () use ($resource, $found, $event, $batch, $delete): Model {
                $record = $this->lock($resource, $found);
                $before = $this->log->snapshot($resource, $record);
                if (! $delete($record)) {
                    throw new ConflictHttpException(Catalog::current()->message('resources.failed'));
                }
                $isKept = $record->exists && ! Trash::holds($record);
                $this->log->write($resource, $isKept && $batch === null ? LoggedEvent::Updated->value : $event, $before, $isKept ? $record : null, $batch);

                return $record;
            });
        } catch (QueryException $refused) {
            // SQLSTATE's class of a constraint, which on a delete is another record's foreign key.
            throw str_starts_with((string) $refused->getCode(), '23')
                ? new ConflictHttpException(Catalog::current()->message('resources.in_use'), $refused)
                : $refused;
        }
        Dispatch::event(new RecordDeleted($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id()));

        return $record;
    }

    /**
     * Writes the position of each record of the list, whose keys come in their new order. False where the list holds others
     * than the browser saw.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $keys  Distinct route keys.
     * @param  string|null  $moved  That of the record that the user moved.
     */
    public function reorder(Resource $resource, string $column, array $keys, ?string $moved, bool $isDescending): bool
    {
        /** @var list<array{Model, array<string, mixed>}>|null $placed */
        $placed = $resource->scopedQuery()->getConnection()->transaction(function () use ($resource, $column, $keys, $moved, $isDescending): ?array {
            $this->hold($resource);
            $query = $resource->scopedQuery();
            $name = $query->getModel()->getRouteKeyName();
            abort_unless(array_all($keys, fn (string $key): bool => Conditions::takesKey($query->getModel(), $name, $key)), 404);
            $found = $query->whereIn($query->qualifyColumn($name), $keys)->orderBy($query->getModel()->getQualifiedKeyName())->lockForUpdate()->get()->keyBy(fn (Model $record): string => (string) RecordKey::of($record->getRouteKey()));
            abort_unless($found->count() === count($keys), 404);
            if ($resource->scopedQuery()->toBase()->getCountForPagination() !== count($keys)) {
                return null;
            }
            $records = array_map(fn (string $key): Model => $found->get($key) ?? abort(404), $keys);

            return $this->arrange($resource, $column, $records, $found->get($moved ?? ''), $isDescending);
        });
        $this->tellPlaced($resource, $placed ?? []);

        return $placed !== null;
    }

    /**
     * Puts a record of a tree under another, or under none, before one of those there or after them all. False where the list
     * holds others than the browser saw, or the tree has no such place.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  string|null  $parent  A route key, as the other two.
     * @param  Closure(Model): (string|null)  $seen  The version that a move to another parent goes over.
     * @param  int  $most  The most records that the list shows as a tree.
     *
     * @throws StaleRecord
     */
    public function move(Resource $resource, Tree $tree, string $column, string $key, ?string $parent, ?string $before, Closure $seen, bool $isDescending, int $most): bool
    {
        /** @var list<array{Model, array<string, mixed>}>|null $placed */
        $placed = $resource->scopedQuery()->getConnection()->transaction(function () use ($resource, $tree, $column, $key, $parent, $before, $seen, $isDescending, $most): ?array {
            $this->hold($resource);
            $record = $this->locked($resource, $key);
            $above = $parent === null ? null : (string) RecordKey::of($this->locked($resource, $parent)->getAttribute($tree->key));
            $next = $before === null ? null : $this->locked($resource, $before);
            $query = $resource->scopedQuery();
            $direction = $isDescending ? SortDirection::Descending : SortDirection::Ascending;
            /** @var list<Model> $beside */
            $beside = array_values($query->where($query->qualifyColumn($tree->parent), $above)->whereKeyNot($record->getKey())
                ->orderBy($query->qualifyColumn($column), $direction)->orderBy($query->getModel()->getQualifiedKeyName(), $direction)->limit($most)->lockForUpdate()->get()->all());
            if (count($beside) === $most) {
                return null;
            }
            $at = $next === null ? count($beside) : array_find_key($beside, fn (Model $one): bool => $one->is($next));
            if ($at === null) {
                return null;
            }
            $from = $record->getAttribute($tree->parent);
            if (($from === null ? null : (string) RecordKey::of($from)) !== $above) {
                if ($above !== null && ! $tree->takes((string) RecordKey::of($record->getAttribute($tree->key)), $above)) {
                    return null;
                }
                $record = $this->update($resource, $record, ['value' => $above], $seen, CellWrite::ofTree($tree));
            }
            array_splice($beside, $at, 0, [$record]);

            return $this->arrange($resource, $column, $beside, $record, $isDescending);
        }, 3);
        $this->tellPlaced($resource, $placed ?? []);

        return $placed !== null;
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function locked(Resource $resource, string $key): Model
    {
        return RecordQuery::ofRoute($resource, $key, isInTrash: false)->lockForUpdate()->firstOrFail();
    }

    /**
     * The log has the record that moved, and not those that made room for it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<Model>  $records  The locked rows in their new order.
     * @param  Model|null  $moved  Null where the request names none, which stands for the first one with another position.
     * @return list<array{Model, array<string, mixed>}> Those whose positions changed.
     */
    private function arrange(Resource $resource, string $column, array $records, ?Model $moved, bool $isDescending): array
    {
        $resource->beforeReorder($records);
        $positions = $moving = [];
        foreach ($records as $at => $record) {
            $position = $isDescending ? count($records) - $at : $at + 1;
            if ($record->getAttribute($column) !== $position) {
                $positions[$at] = $position;
                $moving[$at] = $record;
            }
        }
        $placed = [];
        if ($moving !== []) {
            $moved ??= array_first($moving);
            $before = $this->log->snapshot($resource, $moved);
            $placed = $this->place($resource, $column, $moving, $positions);
            $this->log->write($resource, 'reorder', $before, $moved);
        }
        $resource->afterReorder($records);

        return $placed;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<array{Model, array<string, mixed>}>  $placed
     */
    private function tellPlaced(Resource $resource, array $placed): void
    {
        foreach ($placed as [$record, $changes]) {
            Dispatch::event(new RecordUpdated($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id(), self::told($record, $changes)));
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  non-empty-array<int, Model>  $records
     * @param  array<int, int>  $positions
     * @return list<array{Model, array<string, mixed>}> Each with what changed.
     */
    private function place(Resource $resource, string $column, array $records, array $positions): array
    {
        $stored = array_map(fn (Model $record): array => $record->getRawOriginal(), $records);
        $version = null;
        foreach ($records as $at => $record) {
            $record->setAttribute($column, $positions[$at]);
            $version = $this->count($resource, $record);
            if ($resource->replacesSave()) {
                $resource->saveRecord($record, []);
                $record->refresh();
                $this->settle($resource, $record, $stored[$at]);
            }
        }
        if (! $resource->replacesSave()) {
            // The order is the list's, and no edit of the record: no model event runs and no time moves.
            $written = array_filter([$column, $version]);
            self::number($records, $written);
            array_map(fn (Model $record): Model => $record->syncOriginalAttributes($written), $records);
        }
        $placed = [];
        foreach ($records as $at => $record) {
            $changes = array_diff_key(self::changesSince($record, $stored[$at]), [(string) $version => true]);
            if ($changes !== []) {
                $placed[] = [$record, $changes];
            }
        }

        return $placed;
    }

    /**
     * Writes the whole numbers that the records hold in the columns, in one statement.
     *
     * @param  non-empty-array<int, Model>  $records
     * @param  array<string>  $columns
     */
    private static function number(array $records, array $columns): void
    {
        $model = $records[array_key_first($records)];
        $query = $model->newQueryWithoutScopes()->toBase();
        $name = $query->getGrammar()->wrap($model->getKeyName());
        $keys = array_map(fn (Model $record): int|string => RecordKey::of($record->getKey()), $records);
        $values = [];
        foreach ($columns as $column) {
            $cases = array_map(fn (Model $record, int|string $key): string => 'when '.$model->getConnection()->escape($key).' then '.RecordVersion::count($record, $column), $records, $keys);
            $values[$column] = new Sql("case {$name} ".implode(' ', $cases).' end');
        }
        $query->whereIn($model->getKeyName(), $keys)->update($values);
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function lock(Resource $resource, Model $found): Model
    {
        $this->hold($resource);

        return $resource->reachedQuery()->whereKey($found->getKey())->lockForUpdate()->firstOrFail();
    }

    /**
     * Locks the owner of related records, or the parent of a nested resource's, before a write of one, and asks for it
     * again. Any other resource has none.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function hold(Resource $resource): void
    {
        if ($resource instanceof ManagedResource) {
            $this->hold($resource->holder);
            // One in the trash takes no change of what it relates.
            $owner = $resource->holder->scopedQuery()->whereKey($resource->owner->getKey())->lockForUpdate()->firstOrFail();
            $this->access->authorize($resource->holder, $resource->ability, $owner);
            abort_unless($resource->registered->manager->isVisible($owner), 404);
        }
        $parents = $resource->parentResource();
        $parent = $resource->parentRecord();
        if ($parents !== null && $parent !== null) {
            $this->access->authorize($parents, 'view', $parents->scopedQuery()->whereKey($parent->getKey())->lockForUpdate()->firstOrFail());
        }
    }

    /**
     * The conflict of a save whose version another save overtook.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  string|null  $seen  The version that the save goes over, or null for any.
     */
    public function overtaken(Resource $resource, Model $record, ?string $seen): ?StaleRecord
    {
        return RecordVersion::isStale($resource, $record, $seen) ? $this->conflict($resource, $record) : null;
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
        return new StaleRecord(new Conflict(new Map($this->values->encoded($record, $this->form->fields($resource, $record))), RecordVersion::tag($resource, $record)));
    }

    /**
     * The values of the record's columns, the keys that each many-to-many field links and the items of each list of related
     * records. An input that no record holds is in none, nor is a value that another table does.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $attributes
     * @return array{array<string, mixed>, array<string, list<string>>, array<string, array<array-key, mixed>>}
     */
    private function split(Resource $resource, array $attributes): array
    {
        $attributes = array_diff_key($attributes, array_flip($this->form->inputs($resource)), RelatedFields::of($resource->resolveForm()->fields));
        $links = array_intersect_key($attributes, Links::of($resource->resolveForm()->fields));
        $lists = array_intersect_key($attributes, RelatedItems::of($resource->resolveForm()->fields));

        return [array_diff_key($attributes, $links, $lists), array_map(fn (mixed $keys): array => RelatedRecords::keys($keys) ?? [], $links), array_filter($lists, is_array(...))];
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $attributes
     */
    private function hand(Resource $resource, Model $record, #[SensitiveParameter] array $attributes): void
    {
        $inputs = $this->inputs($resource, $attributes);
        if ($inputs !== []) {
            $resource->onInputs($record, $inputs);
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    private function inputs(Resource $resource, #[SensitiveParameter] array $attributes): array
    {
        return array_intersect_key($attributes, array_flip($this->form->inputs($resource)));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, array<array-key, mixed>>  $lists
     * @return array<string, SavedItems> Those that changed.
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
                $saved = $field->isBelongsTo() ? null : $this->items->saveOne($record, $field, $items)[1];
                $changed[$name] = $saved === null ? null : SavedItems::of($saved);

                continue;
            }
            /** @var list<array<string, mixed>> $items */
            $changed[$name] = $this->items->save($record, $field, $items);
        }

        return array_filter($changed);
    }

    /**
     * Writes the related records whose keys the record holds.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, array<array-key, mixed>>  $lists
     * @return array{array<string, mixed>, array<string, SavedItems>} The keys of those that it created, and those that changed.
     */
    private function precede(Resource $resource, Model $record, array $lists): array
    {
        $keys = $changed = [];
        foreach (RelatedItems::of($resource->resolveForm()->fields) as $name => $field) {
            if ($field instanceof RelatedRecord && $field->isBelongsTo() && isset($lists[$name])) {
                /** @var array<string, mixed> $item */
                $item = $lists[$name];
                [$created, $saved] = $this->items->saveOne($record, $field, $item);
                $keys = [...$keys, ...$created];
                if ($saved !== null) {
                    $changed[$name] = SavedItems::of($saved);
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
     * @param  array<string, Change>  $changes
     * @return array<string, mixed>
     */
    private static function newOf(array $changes): array
    {
        return array_map(fn (Change $change): mixed => $change->new, $changes);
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
     * @return array<string, Change> Those that changed.
     */
    private function link(Resource $resource, Model $record, array $links): array
    {
        $declared = Links::of($resource->resolveForm()->fields);

        return array_filter(Arr::map($links, fn (array $keys, string $name): ?Change => Links::sync($record, $declared[$name], $keys)));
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
