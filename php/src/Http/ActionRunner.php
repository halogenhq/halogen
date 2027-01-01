<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\ActionChange;
use Halogen\Action\ActionResult;
use Halogen\Action\BoundAction;
use Halogen\Action\BulkAction;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\Fail;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\Input;
use Halogen\Action\ReportedChanges;
use Halogen\Action\ResourceAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Action\Skip;
use Halogen\ActivityLog\ActivityRecorder;
use Halogen\Broadcasting\WriteAnnouncer;
use Halogen\Eloquent\Trash;
use Halogen\Events\ActionRan;
use Halogen\Events\BulkActionRan;
use Halogen\PanelDefinition;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\RelationLinks;
use Halogen\Resource;
use Halogen\Runs\QueuedChunk;
use Halogen\Schema\Outcome;
use Halogen\Stores\StoredRecord;
use Halogen\Support\Dispatch;
use Halogen\Support\RecordKey;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Connection;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Date;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use LogicException;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;
use Throwable;

/**
 * Runs an action on the rows as they are by then, which it locks and asks about again: another request may have moved one
 * out of the user's reach, or changed what the action's policy and its conditions decide by.
 *
 * @internal
 */
final readonly class ActionRunner
{
    // A run in a request stops between two records once it is spent, rather than meet the server's own limit halfway.
    private const int SECONDS_IN_REQUEST = 20;

    public function __construct(
        private PanelDefinition $panel,
        private ResourceAccess $access,
        private RecordWriter $writer,
        private RecordValues $values,
        private RelationLinks $links,
        private WriteAnnouncer $announcer,
        private ActivityRecorder $log,
        private ReportedChanges $reported,
    ) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  string|null  $version  The record's as the user saw it, or null to compare none.
     * @param  UndoLog|null  $undo  Takes what the record held before.
     */
    public function onRecord(Resource $resource, BoundAction $action, Model $found, Input|ModalInput $input, ?string $version, ?UndoLog $undo = null): ?ActionResult
    {
        $handler = $action->handler;
        if (! $handler instanceof Action) {
            throw new LogicException("[{$action->name}] runs on no record.");
        }
        $run = fn (Model $record): ?ActionResult => $this->watched($resource, $record, fn (): ?ActionResult => $input instanceof ModalInput
            ? $input->handle($action->leavesTransactions() ? null : StoredRecord::connection($resource, $record), fn (Input $input): ?ActionResult => $handler->handle($record, $input))
            : $handler->handle($record, $input), $action->name, null, $undo,
            fn (array $changes, array $reported): object => new ActionRan($this->panel->id, ManagedResource::classOf($resource), $record, $action->name, Auth::id(), $changes, $reported));

        return $action->answered($this->onLocked($resource, $action, $found, $run, $version));
    }

    /**
     * @template TResult
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Closure(Model): TResult  $run
     * @param  string|null  $version  The record's as the user saw it, or null to compare none.
     * @return TResult
     */
    public function onLocked(Resource $resource, BoundAction $action, Model $found, Closure $run, ?string $version = null): mixed
    {
        $isUnlocked = $action->leavesTransactions();
        $go = function () use ($resource, $action, $found, $run, $version, $isUnlocked): mixed {
            $record = $isUnlocked ? $resource->reachedQuery()->whereKey($found->getKey())->firstOrFail() : $this->writer->lock($resource, $found);
            if (RecordVersion::isStale($resource, $record, $version)) {
                throw new ConflictHttpException(Catalog::current()->message('actions.changed_since_opened', ['label' => $resource->modelLabel()]));
            }
            $this->access->authorizeAction($resource, $action, $record);

            return $run($record);
        };

        return $isUnlocked ? $go() : StoredRecord::connection($resource, $found)->transaction($go);
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function onResource(Resource $resource, BoundAction $action, Input|ModalInput $input): ?ActionResult
    {
        $handler = $action->handler;
        if (! $handler instanceof ResourceAction) {
            throw new LogicException("[{$action->name}] runs on records.");
        }
        $result = $input instanceof ModalInput ? $input->handle(null, $handler->handle(...)) : $handler->handle($input);
        $this->log->ran($resource, $action->name);
        Dispatch::event(PageResource::ran($this->panel->id, $resource, $action->name));

        return $action->answered($result);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $keys
     * @param  array<string>  $versions  Those of the records as the list showed them, by key.
     * @param  UndoLog|null  $undo  Takes what each record held before.
     * @param  BulkOutcome|null  $outcome  Takes what the run did with each record, for a caller that tells it beside the action's own answer.
     * @param  bool  $isLink  Whether a one-time link asks for the file, which has every record of the toast that the click showed, or isn't made.
     */
    public function onSelection(Resource $resource, BoundAction $action, array $keys, Input $input, array $versions, ?UndoLog $undo = null, ?QueuedChunk $chunk = null, ?BulkOutcome $outcome = null, bool $isLink = false): BulkOutcome|ActionResult
    {
        $outcome ??= $chunk->outcome ?? BulkOutcome::of($action);
        $run = new BulkRun($resource, $action, $input, $versions, $chunk->run ?? (string) Str::ulid(), $undo, $isLink);
        $connection = StoredRecord::connection($resource);

        return $action->answered($this->announcer->gather(fn (): BulkOutcome|ActionResult => $this->select($connection, $run, $keys, $outcome, $chunk)));
    }

    /**
     * The keys of the selected records that the user may run a download on, which asks again as it makes the file.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $keys
     * @param  array<string>  $versions
     * @return list<string>
     */
    public function taken(Resource $resource, BoundAction $action, array $keys, Input $input, array $versions, BulkOutcome $outcome): array
    {
        [$records, $titles] = $this->records(new BulkRun($resource, $action, $input, $versions, (string) Str::ulid()), $keys, $outcome);
        $taken = array_map(strval(...), array_keys($records));
        foreach ($taken as $key) {
            $outcome->succeed($key, $titles[$key]);
        }

        return $taken;
    }

    /** @param list<string> $keys */
    private function select(Connection $connection, BulkRun $run, array $keys, BulkOutcome $outcome, ?QueuedChunk $chunk): BulkOutcome|ActionResult
    {
        $action = $run->action;
        if ($action->handler instanceof BulkCollectionAction) {
            return $this->together($connection, $action->handler, $run, $keys, $outcome) ?? $outcome;
        }
        if ($action->own()->isAtomic ?? false) {
            $this->allOrNone($connection, $run, $keys, $outcome);

            return $outcome;
        }
        $end = Date::now()->addSeconds(self::SECONDS_IN_REQUEST);
        $detached = [];
        foreach ($keys as $at => $key) {
            if ($chunk === null && Date::now()->isAfter($end)) {
                foreach (array_slice($keys, $at) as $left) {
                    $outcome->leave(Outcome::NotAttempted, $left, reason: Catalog::current()->message('actions.queued.out_of_time'));
                }
                break;
            }
            $chunk?->advance($key);
            $this->attempt($connection, $run, $key, $outcome, $detached);
        }
        if ($run->resource instanceof ManagedResource && $detached !== []) {
            // The records are detached already, so a log that fails is no failure of the run.
            rescue(fn () => $this->log->linked($run->resource, detached: $detached));
        }

        return $outcome;
    }

    /** @param list<string> $keys */
    private function allOrNone(Connection $connection, BulkRun $run, array $keys, BulkOutcome $outcome): void
    {
        try {
            $connection->transaction(function () use ($connection, $run, $keys, $outcome): void {
                foreach ($keys as $key) {
                    // A savepoint, so that a record left out takes its own writes alone.
                    $failure = $this->attempt($connection, $run, $key, $outcome);
                    if ($failure !== null) {
                        throw $failure;
                    }
                }
            });
        } catch (Throwable $failure) {
            if (! $outcome->hasFailed()) {
                report($failure);
            }
            $outcome->undo($keys);
            $run->undo?->clear();
        }
    }

    /**
     * What failed the record, where it wasn't left out on purpose.
     *
     * @param  list<Model>  $detached  Takes the record that the run detached from its owner.
     */
    private function attempt(Connection $connection, BulkRun $run, string $key, BulkOutcome $outcome, array &$detached = []): ?Throwable
    {
        $title = $unlinked = null;
        try {
            $isUnlocked = $run->action->leavesTransactions();
            $go = function () use ($run, $key, $isUnlocked, &$title, &$unlinked): void {
                if (! $isUnlocked) {
                    $this->writer->hold($run->resource);
                }
                $record = $this->selected($run, $key, $title);
                $write = match ($run->action->definition::class) {
                    DeleteBulkAction::class => $this->writer->delete(...),
                    RestoreBulkAction::class => $this->writer->restore(...),
                    ForceDeleteBulkAction::class => $this->writer->forceDelete(...),
                    default => null,
                };
                if ($write !== null) {
                    $written = $write($run->resource, $record, $run->batch);
                    if ($run->action->isBuiltin('delete') && Trash::holds($written)) {
                        $run->undo?->trash($record);
                    }

                    return;
                }
                if ($run->resource instanceof ManagedResource && ($run->action->isBuiltin('detach') || $run->action->isBuiltin('dissociate'))) {
                    $this->links->unlink($run->resource, $run->action, $record, $run->batch);
                    $unlinked = $run->resource->join() === null ? null : $record;

                    return;
                }
                $handler = $run->action->handler;
                if (! $handler instanceof BulkAction) {
                    throw new LogicException("[{$run->action->name}] is no bulk action.");
                }
                $this->watched($run->resource, $record, fn () => $handler->handle($record, $run->input), $run->action->name, $run->batch, $run->undo, fn (array $changes, array $reported): object => $this->ran($run, $record, $changes, $reported));
            };
            $isUnlocked ? $go() : $connection->transaction($go);
            $outcome->succeed($key, $title);
            if ($unlinked !== null) {
                $detached[] = $unlinked;
            }
        } catch (Skip $skipped) {
            $outcome->leave(Outcome::Rejected, $key, $title, $skipped->getMessage());
        } catch (Throwable $failure) {
            $outcome->leave(Outcome::Failed, $key, $title, self::reason($failure));

            return $failure;
        }

        return null;
    }

    /**
     * The selected records that the user may run the action on, by key, and their titles.
     *
     * @param  list<string>  $keys
     * @return array{array<Model>, array<string|null>}
     */
    private function records(BulkRun $run, array $keys, BulkOutcome $outcome): array
    {
        $records = $titles = [];
        foreach ($keys as $key) {
            $title = null;
            try {
                $records[$key] = $this->selected($run, $key, $title);
                $titles[$key] = $title;
            } catch (Skip $skipped) {
                $outcome->leave(Outcome::Rejected, $key, $title, $skipped->getMessage());
            }
        }

        return [$records, $titles];
    }

    /**
     * @param  BulkCollectionAction<Model, Input>  $handler
     * @param  list<string>  $keys
     */
    private function together(Connection $connection, BulkCollectionAction $handler, BulkRun $run, array $keys, BulkOutcome $outcome): ?ActionResult
    {
        $records = $titles = [];
        try {
            $go = function () use ($handler, $run, $keys, $outcome, &$records, &$titles): ?ActionResult {
                if (! $run->action->leavesTransactions()) {
                    $this->writer->hold($run->resource);
                }
                [$records, $titles] = $this->records($run, $keys, $outcome);
                if ($run->isLink && $outcome->leftAny()) {
                    // The toast of the click named the records of the file, so it has all of them or none.
                    foreach (array_keys($records) as $key) {
                        $outcome->succeed((string) $key, $titles[$key]);
                    }
                    $outcome->undo($keys);
                    $records = [];
                }
                if ($records === []) {
                    return null;
                }
                $stored = array_map(fn (Model $record): array => $record->getRawOriginal(), $records);
                $before = array_map(fn (Model $record): ?Model => $this->log->snapshot($run->resource, $record), $records);
                $result = $handler->handle(new Collection(array_values($records)), $run->input);
                foreach ($records as $key => $record) {
                    if ($run->resource->recordStore() !== null) {
                        StoredRecord::reread($run->resource, $record);
                    }
                    $this->writer->keep($run->resource, $record);
                    $this->log->write($run->resource, $run->action->name, $before[$key], $record, $run->batch);
                    $run->undo?->add($run->resource, $record, $stored[$key]);
                    Dispatch::event($this->ran($run, $record, self::changes($record, $stored[$key])));
                }

                return $result;
            };
            $result = $run->action->leavesTransactions() ? $go() : $connection->transaction($go);
        } catch (Throwable $failure) {
            $run->undo?->clear();
            foreach (array_keys($records) as $key) {
                $failure instanceof Skip
                    ? $outcome->leave(Outcome::Rejected, (string) $key, $titles[$key], $failure->getMessage())
                    : $outcome->leave(Outcome::Failed, (string) $key, $titles[$key], self::reason($failure));
            }

            return null;
        }
        foreach (array_keys($records) as $key) {
            $outcome->succeed((string) $key, $titles[$key]);
        }

        return $result;
    }

    /**
     * The row that a selection's key names, once the user may run the action on it: locked, unless the run is in no transaction.
     *
     * @param-out string|null $title
     *
     * @throws Skip
     */
    private function selected(BulkRun $run, string $key, ?string &$title): Model
    {
        $found = RecordQuery::ofRoute($run->resource, $key);
        $record = ($run->action->leavesTransactions() ? $found : $found->lockForUpdate())->first();
        // A collation may find one record by two spellings of its key, and the run takes it once.
        if ($record === null || (string) RecordKey::of($record->getRouteKey()) !== $key) {
            throw new Skip;
        }
        $title = $this->access->allows($run->resource, 'view', $record) ? $this->values->title($run->resource, $record) : null;
        $seen = $run->versions[$key] ?? null;
        if (RecordVersion::isStale($run->resource, $record, $seen)) {
            throw new Skip(Catalog::current()->message('bulk_actions.changed_since_selected'));
        }
        if (! $run->action->isVisible($record) || $run->action->isDisabled($record)) {
            throw new Skip;
        }
        $answer = $this->access->answers($run->resource, $run->action, $record);

        return $answer->allowed() ? $record : throw new Skip(ActionStates::reason($answer) ?? '');
    }

    /**
     * @param  array<string, mixed>  $changes
     * @param  list<ActionChange>  $reported
     */
    private function ran(BulkRun $run, Model $record, array $changes, array $reported = []): BulkActionRan
    {
        return new BulkActionRan($this->panel->id, ManagedResource::classOf($run->resource), $record, $run->action->name, Auth::id(), $changes, $run->batch, $reported);
    }

    /**
     * @template TResult
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Closure(): TResult  $handle
     * @param  Closure(array<string, mixed>, list<ActionChange>): object  $event
     * @return TResult
     */
    private function watched(Resource $resource, Model $record, Closure $handle, string $action, ?string $batch, ?UndoLog $undo, Closure $event): mixed
    {
        $before = $this->log->snapshot($resource, $record);
        $stored = $record->getRawOriginal();
        [$result, $reported] = $this->reported->during($handle);
        if ($resource->recordStore() !== null) {
            // The action wrote through the store, past the record.
            StoredRecord::reread($resource, $record);
        }
        $this->writer->keep($resource, $record);
        $this->log->write($resource, $action, $before, $record, $batch, reported: $reported);
        $undo?->add($resource, $record, $stored);
        Dispatch::event($event(self::changes($record, $stored), $reported));

        return $result;
    }

    /**
     * @param  array<string, mixed>  $stored
     * @return array<string, mixed>
     */
    private static function changes(Model $record, array $stored): array
    {
        $changed = array_filter($record->getRawOriginal(), fn (mixed $value, string $name): bool => ! array_key_exists($name, $stored) || $stored[$name] !== $value, ARRAY_FILTER_USE_BOTH);

        return RecordWriter::told($record, $changed);
    }

    /** The message that a failure gives the user. Any other is reported, and says nothing. */
    public static function reason(Throwable $failure): ?string
    {
        $isWritten = $failure instanceof Fail || $failure instanceof AuthorizationException || $failure instanceof ValidationException
            || $failure instanceof HttpExceptionInterface && $failure->getStatusCode() < 500;
        if (! $isWritten) {
            report($failure);
        }

        return $isWritten ? $failure->getMessage() : null;
    }
}
