<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\ActionResult;
use Halogen\Action\BoundAction;
use Halogen\Action\BulkAction;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\Fail;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\Input;
use Halogen\Action\ResourceAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Action\Skip;
use Halogen\Events\ActionRan;
use Halogen\Events\BulkActionRan;
use Halogen\PanelDefinition;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\RelationLinks;
use Halogen\Resource;
use Halogen\Schema\Outcome;
use Halogen\Tenancy\TenantOwnership;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Connection;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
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
    public function __construct(
        private PanelDefinition $panel,
        private ResourceAccess $access,
        private RecordWriter $writer,
        private RecordValues $values,
        private TenantOwnership $tenant,
        private RelationLinks $links,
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
            ? $input->handle($record->getConnection(), fn (Input $input): ?ActionResult => $handler->handle($record, $input))
            : $handler->handle($record, $input),
            fn (array $changes): object => new ActionRan($this->panel->id, ManagedResource::classOf($resource), $record, $action->name, Auth::id(), $changes), $undo);

        return $this->onLocked($resource, $action, $found, $run, $version);
    }

    /**
     * @template TResult
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Closure(Model): TResult  $run
     * @return TResult
     */
    public function onLocked(Resource $resource, BoundAction $action, Model $found, Closure $run, ?string $version = null): mixed
    {
        // A file streams once the transaction would be over.
        $isDownload = $action->own()->isDownload ?? false;
        $go = function () use ($resource, $action, $found, $run, $version, $isDownload): mixed {
            $record = $isDownload ? $resource->reachedQuery()->whereKey($found->getKey())->firstOrFail() : $this->writer->lock($resource, $found);
            if ($action->isVersioned() && $version !== null && ! hash_equals((string) RecordVersion::of($resource, $record), $version)) {
                throw new ConflictHttpException(Catalog::current()->message('actions.changed_since_opened', ['label' => $resource->modelLabel()]));
            }
            $this->access->authorizeAction($resource, $action, $record);

            return $run($record);
        };

        return $isDownload ? $go() : $found->getConnection()->transaction($go);
    }

    /** @param \Halogen\Resource<Model> $resource */
    public function onResource(Resource $resource, BoundAction $action, ModalInput $input): ?ActionResult
    {
        $handler = $action->handler;
        if (! $handler instanceof ResourceAction) {
            throw new LogicException("[{$action->name}] runs on records.");
        }
        $result = $input->handle(null, $handler->handle(...));
        event(PageResource::ran($this->panel->id, $resource, $action->name));

        return $result;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $keys
     * @param  array<string>  $versions  Those of the records as the list showed them, by key.
     * @param  UndoLog|null  $undo  Takes what each record held before.
     */
    public function onSelection(Resource $resource, BoundAction $action, array $keys, Input $input, array $versions, ?UndoLog $undo = null): BulkOutcome|ActionResult
    {
        $outcome = new BulkOutcome($action);
        $run = new BulkRun($resource, $action, $input, $versions, (string) Str::ulid(), $undo);
        $connection = (new ($resource->model()))->getConnection();
        if ($action->handler instanceof BulkCollectionAction) {
            return $this->together($connection, $action->handler, $run, $keys, $outcome) ?? $outcome;
        }
        if ($action->own()->isAtomic ?? false) {
            $this->allOrNone($connection, $run, $keys, $outcome);

            return $outcome;
        }
        foreach ($keys as $key) {
            $this->attempt($connection, $run, $key, $outcome);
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

    /** What failed the record, where it wasn't left out on purpose. */
    private function attempt(Connection $connection, BulkRun $run, string $key, BulkOutcome $outcome): ?Throwable
    {
        $title = null;
        try {
            $connection->transaction(function () use ($run, $key, &$title): void {
                $this->writer->hold($run->resource);
                $record = $this->selected($run, $key, $title);
                $write = match ($run->action->definition::class) {
                    DeleteBulkAction::class => $this->writer->delete(...),
                    RestoreBulkAction::class => $this->writer->restore(...),
                    ForceDeleteBulkAction::class => $this->writer->forceDelete(...),
                    default => null,
                };
                if ($write !== null) {
                    $write($run->resource, $record);
                    if ($run->action->isBuiltin('delete') && $record::isSoftDeletable()) {
                        $run->undo?->trash($record);
                    }

                    return;
                }
                if ($run->resource instanceof ManagedResource && ($run->action->isBuiltin('detach') || $run->action->isBuiltin('dissociate'))) {
                    $this->links->unlink($run->resource, $run->action, $record);

                    return;
                }
                $handler = $run->action->handler;
                if (! $handler instanceof BulkAction) {
                    throw new LogicException("[{$run->action->name}] is no bulk action.");
                }
                $this->watched($run->resource, $record, fn () => $handler->handle($record, $run->input), fn (array $changes): object => $this->ran($run, $record, $changes), $run->undo);
            });
            $outcome->succeed($key, $title);
        } catch (Skip $skipped) {
            $outcome->leave(Outcome::Rejected, $key, $title, $skipped->getMessage());
        } catch (Throwable $failure) {
            $outcome->leave(Outcome::Failed, $key, $title, self::written($failure));

            return $failure;
        }

        return null;
    }

    /**
     * @param  BulkCollectionAction<Model, Input>  $handler
     * @param  list<string>  $keys
     */
    private function together(Connection $connection, BulkCollectionAction $handler, BulkRun $run, array $keys, BulkOutcome $outcome): ?ActionResult
    {
        $records = $titles = [];
        try {
            $result = $connection->transaction(function () use ($handler, $run, $keys, $outcome, &$records, &$titles): ?ActionResult {
                $this->writer->hold($run->resource);
                foreach ($keys as $key) {
                    $title = null;
                    try {
                        $records[$key] = $this->selected($run, $key, $title);
                        $titles[$key] = $title;
                    } catch (Skip $skipped) {
                        $outcome->leave(Outcome::Rejected, $key, $title, $skipped->getMessage());
                    }
                }
                if ($records === []) {
                    return null;
                }
                $stored = array_map(fn (Model $record): array => $record->getRawOriginal(), $records);
                $result = $handler->handle(new Collection(array_values($records)), $run->input);
                foreach ($records as $key => $record) {
                    $this->keep($run->resource, $record);
                    $run->undo?->add($run->resource, $record, $stored[$key]);
                    event($this->ran($run, $record, self::changes($record, $stored[$key])));
                }

                return $result;
            });
        } catch (Throwable $failure) {
            $run->undo?->clear();
            foreach (array_keys($records) as $key) {
                $failure instanceof Skip
                    ? $outcome->leave(Outcome::Rejected, (string) $key, $titles[$key], $failure->getMessage())
                    : $outcome->leave(Outcome::Failed, (string) $key, $titles[$key], self::written($failure));
            }

            return null;
        }
        foreach (array_keys($records) as $key) {
            $outcome->succeed((string) $key, $titles[$key]);
        }

        return $result;
    }

    /**
     * The locked row that a selection's key names, once the user may run the action on it.
     *
     * @param-out string|null $title
     *
     * @throws Skip
     */
    private function selected(BulkRun $run, string $key, ?string &$title): Model
    {
        $record = RecordQuery::ofRoute($run->resource, $key)->lockForUpdate()->first() ?? throw new Skip;
        $title = $this->values->title($run->resource, $record);
        $seen = $run->versions[$key] ?? null;
        if ($run->action->isVersioned() && $seen !== null && ! hash_equals((string) RecordVersion::of($run->resource, $record), $seen)) {
            throw new Skip(Catalog::current()->message('bulk_actions.changed_since_selected'));
        }
        if (! $run->action->isVisible($record) || $run->action->isDisabled($record)) {
            throw new Skip;
        }
        $answer = $this->access->answers($run->resource, $run->action, $record);

        return $answer->allowed() ? $record : throw new Skip(ActionStates::reason($answer) ?? '');
    }

    /** @param array<string, mixed> $changes */
    private function ran(BulkRun $run, Model $record, array $changes): BulkActionRan
    {
        return new BulkActionRan($this->panel->id, ManagedResource::classOf($run->resource), $record, $run->action->name, Auth::id(), $changes, $run->batch);
    }

    /**
     * @template TResult
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Closure(): TResult  $handle
     * @param  Closure(array<string, mixed>): object  $event
     * @return TResult
     */
    private function watched(Resource $resource, Model $record, Closure $handle, Closure $event, ?UndoLog $undo): mixed
    {
        $stored = $record->getRawOriginal();
        $result = $handle();
        $this->keep($resource, $record);
        $undo?->add($resource, $record, $stored);
        event($event(self::changes($record, $stored)));

        return $result;
    }

    /**
     * Refuses a run that gave the record to another tenant. One that deleted it leaves nothing to ask about.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function keep(Resource $resource, Model $record): void
    {
        if ($this->tenant->keepsToTenant($resource) && $record->newQueryWithoutScopes()->whereKey($record->getKey())->exists()) {
            $this->tenant->check($resource, $record);
        }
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
    private static function written(Throwable $failure): ?string
    {
        $isWritten = $failure instanceof Fail || $failure instanceof AuthorizationException || $failure instanceof ValidationException
            || $failure instanceof HttpExceptionInterface && $failure->getStatusCode() < 500;
        if (! $isWritten) {
            report($failure);
        }

        return $isWritten ? $failure->getMessage() : null;
    }
}
