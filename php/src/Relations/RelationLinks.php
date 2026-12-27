<?php

declare(strict_types=1);

namespace Halogen\Relations;

use Halogen\Action\BoundAction;
use Halogen\Action\LinkAction;
use Halogen\ActivityLog\ActivityRecorder;
use Halogen\Broadcasting\WriteAnnouncer;
use Halogen\Events\ActionRan;
use Halogen\Form\RecordsSelect;
use Halogen\Http\Catalog;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordVersion;
use Halogen\Http\RecordWriter;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\PanelDefinition;
use Halogen\Support\Dispatch;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\UniqueConstraintViolationException;
use Illuminate\Support\Facades\Auth;
use Illuminate\Validation\ValidationException;
use LogicException;

/**
 * Links records to their owner and unlinks them, with both sides as the write finds them.
 *
 * @internal
 */
final readonly class RelationLinks
{
    public function __construct(
        private PanelDefinition $panel,
        private ResourceAccess $access,
        private RecordWriter $writer,
        private RelatedRecords $related,
        private TenantOwnership $tenant,
        private WriteAnnouncer $announcer,
        private ActivityRecorder $log,
    ) {}

    /**
     * Links every record, or none where one of them can't be.
     *
     * @param  array<string, mixed>  $values  The modal's: the records, and what each row of the join table holds.
     *
     * @throws ValidationException
     */
    public function link(ManagedResource $resource, BoundAction $action, array $values): void
    {
        $picker = $action->definition;
        if (! $picker instanceof LinkAction) {
            throw new LogicException("[{$action->name}] links nothing.");
        }
        $keys = RelatedRecords::keys($values[RecordsSelect::NAME] ?? null) ?? [];
        // In one order, so that two links at once don't wait for each other.
        sort($keys, SORT_NATURAL);
        $row = array_diff_key($values, [RecordsSelect::NAME => true]);
        try {
            $this->announcer->gather(fn () => $resource->owner->getConnection()->transaction(function () use ($resource, $action, $picker, $keys, $row): void {
                $this->writer->hold($resource);
                $this->access->authorizeAction($resource, $action, null);
                $offered = $resource->linkable($picker);
                $attached = [];
                foreach ($keys as $key) {
                    $record = RecordQuery::whereKeyIs($this->related->offered($offered, null), $offered->key, $key)->lockForUpdate()->first();
                    if ($record === null || ! $this->access->relinks($resource, $record)) {
                        throw self::invalid();
                    }
                    $this->access->authorize($resource, 'update', $record);
                    $this->add($resource, $action, $record, $row);
                    $attached[] = $record;
                }
                if ($resource->join() !== null) {
                    $this->log->linked($resource, attached: $attached);
                }
            }));
        } catch (UniqueConstraintViolationException $taken) {
            // Another link came first.
            throw $resource->join() === null ? $taken : self::invalid();
        }
    }

    /**
     * @param  Model  $record  The locked row.
     * @param  string|null  $batch  The run that unlinks it among others, which tells the owner's timeline of them together.
     */
    public function unlink(ManagedResource $resource, BoundAction $action, Model $record, ?string $batch = null): void
    {
        $before = $this->log->snapshot($resource, $record);
        $join = $resource->join();
        if ($join === null) {
            $this->fill($resource, $record, array_map(fn (): null => null, $resource->foreignKey()));
        } elseif ($join->detach($record) === 0) {
            abort(404);
        }
        $this->tell($resource, $action, $before, $record, $batch);
        if ($join !== null && $batch === null) {
            $this->log->linked($resource, detached: [$record]);
        }
    }

    /** @param array<string, mixed> $row */
    private function add(ManagedResource $resource, BoundAction $action, Model $record, array $row): void
    {
        $before = $this->log->snapshot($resource, $record);
        $join = $resource->join();
        if ($join === null) {
            $this->fill($resource, $record, $resource->foreignKey());
        } else {
            $join->attach($record, $row);
        }
        $this->tenant->check($resource, $record);
        $this->tell($resource, $action, $before, $record);
    }

    /** @param array<string, mixed> $columns */
    private function fill(ManagedResource $resource, Model $record, array $columns): void
    {
        // The column is one of the record's own, which a lock keeps.
        $this->access->refuseLocked($resource, $record);
        $version = $resource->resolveVersion()?->name();
        if ($version !== null) {
            $columns[$version] = RecordVersion::count($record, $version) + 1;
        }
        $record->forceFill($columns)->saveOrFail();
    }

    private function tell(ManagedResource $resource, BoundAction $action, ?Model $before, Model $record, ?string $batch = null): void
    {
        $this->log->write($resource, $action->name, $before, $record, $batch);
        Dispatch::event(new ActionRan($this->panel->id, $resource->related::class, $record, $action->name, Auth::id(), RecordWriter::told($record, $record->getChanges())));
    }

    private static function invalid(): ValidationException
    {
        return ValidationException::withMessages([RecordsSelect::NAME => Catalog::current()->message('validation.record')]);
    }
}
