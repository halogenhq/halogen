<?php

declare(strict_types=1);

namespace Halogen\Http;

use DateTimeInterface;
use Halogen\Action\ReplicateAction;
use Halogen\ActivityLog\ActivityRecorder;
use Halogen\ActivityLog\LoggedEvent;
use Halogen\Events\RecordCreated;
use Halogen\Events\RecordDeleted;
use Halogen\Events\RecordUpdated;
use Halogen\Files\FileSaves;
use Halogen\Form\Field;
use Halogen\Form\FileUpload;
use Halogen\Form\Form;
use Halogen\PanelDefinition;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Conflict;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\QueryException;
use Illuminate\Http\Request;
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
        private ActivityRecorder $log,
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
            [$columns, $links] = $this->split($resource, $resource->mutateBeforeCreate($attributes));
            $record->forceFill([...$columns, ...($resource instanceof ManagedResource ? $resource->foreignKey() : [])]);
            $this->tenant->fill($resource, $record);
            $resource->beforeCreate($record);
            $record->saveOrFail();
            $this->tenant->attach($resource, $record);
            if ($resource instanceof ManagedResource) {
                $resource->join()?->attach($record);
            }
            $this->link($resource, $record, $links);
            $resource->afterCreate($record);
            $this->tenant->check($resource, $record);
            $this->log->write($resource, LoggedEvent::Created->value, null, $record);

            return $links;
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
        $fields = $this->form->fields($resource, null);
        // A value that the user doesn't see on the record would show on their copy, and a file is one record's.
        $copied = array_values(array_filter($this->form->fields($resource, $source), fn (Field $field): bool => ! $field->isWriteOnly() && ! $field instanceof FileUpload
            && $field->writesOn(Operation::Create) && ! in_array($field->name(), $action->excluded, true)));
        $values = $this->values->fields($source, $copied);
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

        return $this->create($resource, $this->form->input($resource, $fields, $values));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $imported  The fields that an import writes, which the page may only show.
     * @param  string|null  $restoredFrom  The entry of the activity log whose earlier values the request puts back.
     *
     * @throws StaleRecord
     */
    public function update(Resource $resource, Model $found, Request $request, array $imported = [], ?string $restoredFrom = null): Model
    {
        /** @var array{Model, array<string, mixed>} $saved */
        $saved = $found->getConnection()->transaction(function () use ($resource, $found, $request, $imported, $restoredFrom): array {
            $record = $this->lock($resource, $found);
            $before = $this->log->snapshot($resource, $record);
            $this->access->authorizeSave($resource, $record);
            $attributes = $this->form->validate($request, $resource, $record, imported: $imported);
            $this->refuseStale($resource, $record, $request);
            $attributes = $this->files->store($resource, $resource->resolveForm()->fields, $record, $attributes);
            [$columns, $links] = $this->split($resource, $resource->mutateBeforeSave($record, $attributes));
            $record->forceFill($columns);
            $resource->beforeSave($record);
            $version = $resource->resolveVersion()?->name();
            if ($version !== null) {
                $record->setAttribute($version, RecordVersion::count($record, $version) + 1);
            }
            $record->saveOrFail();
            $changes = [...$record->getChanges(), ...$this->link($resource, $record, $links)];
            if ($version !== null) {
                unset($changes[$version]);
            }
            $resource->afterSave($record);
            $this->tenant->check($resource, $record);
            // A save that counts writes a record with no change too.
            $changes = array_diff_key($changes, [(string) $record->getUpdatedAtColumn() => true]) === [] ? [] : $changes;
            if ($changes !== []) {
                $this->log->write($resource, ($restoredFrom === null ? LoggedEvent::Updated : LoggedEvent::ValuesRestored)->value, $before, $record, restoredFrom: $restoredFrom);
            }

            return [$record, $changes];
        });
        [$record, $changes] = $saved;
        if ($changes !== []) {
            event(new RecordUpdated($this->panel->id, ManagedResource::classOf($resource), $record, Auth::id(), self::told($record, $changes)));
        }

        return $record;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  string|null  $batch  The run that deletes it among others.
     */
    public function delete(Resource $resource, Model $found, ?string $batch = null): void
    {
        try {
            $record = $found->getConnection()->transaction(function () use ($resource, $found, $batch): Model {
                $record = $this->lock($resource, $found);
                $before = $this->log->snapshot($resource, $record);
                $this->access->authorize($resource, 'delete', $record);
                $this->files->delete($resource, $record);
                $resource->beforeDelete($record);
                if ($record->delete() !== true) {
                    throw new ConflictHttpException(Catalog::current()->message('resources.failed'));
                }
                $resource->afterDelete($record);
                $this->log->write($resource, $batch === null ? LoggedEvent::Deleted->value : 'delete', $before, null, $batch);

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
    private function refuseStale(Resource $resource, Model $record, Request $request): void
    {
        $sent = $request->input('version');
        $current = RecordVersion::of($resource, $record);
        if ($sent === null || is_scalar($sent) && hash_equals((string) $current, (string) $sent)) {
            return;
        }

        throw new StaleRecord(new Conflict(new Map($this->values->encoded($record, $this->form->fields($resource, $record))), $current));
    }

    /**
     * The values of the record's columns, and the keys that each many-to-many field links. An input that no record holds is in neither.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $attributes
     * @return array{array<string, mixed>, array<string, list<string>>}
     */
    private function split(Resource $resource, array $attributes): array
    {
        $attributes = array_diff_key($attributes, array_flip($this->form->inputs($resource)));
        $links = array_intersect_key($attributes, Links::of($resource->resolveForm()->fields));

        return [array_diff_key($attributes, $links), array_map(fn (mixed $keys): array => RelatedRecords::keys($keys) ?? [], $links)];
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
