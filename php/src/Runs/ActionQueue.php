<?php

declare(strict_types=1);

namespace Halogen\Runs;

use Halogen\Action\Action;
use Halogen\Action\ActionKind;
use Halogen\Action\ActionResult;
use Halogen\Action\BoundAction;
use Halogen\Action\BulkCollectionAction;
use Halogen\Broadcasting\RunProgress;
use Halogen\Events\QueuedActionEnd;
use Halogen\Events\QueuedActionEnded;
use Halogen\Events\QueuedActionStarted;
use Halogen\Http\ActionForm;
use Halogen\Http\ActionRunner;
use Halogen\Http\BulkOutcome;
use Halogen\Http\Catalog;
use Halogen\Http\PageResource;
use Halogen\Http\RecordQuery;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Notification;
use Halogen\Notifications\StoredNotification;
use Halogen\PanelDefinition;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Outcome;
use Halogen\Schema\Status;
use Halogen\Support\Dispatch;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Transfers\Origin;
use Halogen\Transfers\PanelSession;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Bus\Batch;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\ModelNotFoundException;
use Illuminate\Support\Facades\Bus;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Notification as Notifications;
use Illuminate\Support\Str;
use Illuminate\Validation\ValidationException;
use LogicException;
use SensitiveParameter;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;
use Throwable;

/**
 * The runs of queued actions: a batch of jobs, each for the user who started it, and a message under the bell at the end.
 *
 * @internal
 */
final readonly class ActionQueue
{
    public const int MAX_RECORDS = 100_000;

    private const int CHUNK = 100;

    public const int TIMEOUT = 60;

    public function __construct(private Application $app, private PanelSession $session) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $keys  The records' route keys, which stay as the request froze them.
     * @param  array<mixed>  $sent  What the browser sent of the modal.
     * @param  array<string>  $versions
     *
     * @throws ValidationException
     */
    public function start(Resource $resource, BoundAction $action, array $keys, #[SensitiveParameter] array $sent, array $versions = []): void
    {
        $catalog = Catalog::current();
        if ($this->dispatch($resource, $action, $keys, $sent, $versions) === null) {
            Notification::make($catalog->message('actions.queued.overlapping', ['label' => $action->label()]))->status(Status::Warning)->send();
        }
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $keys
     * @param  array<mixed>  $sent
     * @param  array<string>  $versions
     * @param  bool  $isOfProgram  Whether a program asks for the run's status later.
     * @return ActionRun|null Null where the action runs already, and runs once at a time.
     *
     * @throws ValidationException
     */
    public function dispatch(Resource $resource, BoundAction $action, array $keys, #[SensitiveParameter] array $sent, array $versions = [], bool $isOfProgram = false): ?ActionRun
    {
        $form = $this->app->make(ActionForm::class);
        // The job reads it again, without the current password, which only the user can give.
        $form->input($resource, $action, $sent);
        $sent = $form->kept($resource, $action, $sent);
        $own = $action->own();
        $isTogether = $action->handler instanceof BulkCollectionAction || $own?->isAtomic === true;
        $run = new ActionRun(
            (string) Str::ulid(),
            Origin::of($this->app->make(PanelDefinition::class), $resource, $this->app->make(CurrentTenant::class)),
            $resource->declaredPath(),
            $action->path(),
            $action->kind,
            $action->label(),
            $own?->successNotificationTitle,
            $own?->failureNotificationTitle,
            count($keys),
            $isTogether ? max(1, count($keys)) : self::CHUNK,
            $isTogether,
            $own->isExclusive ?? false,
        );
        if ($run->isExclusive && ! Cache::lock($run->lock(), ActionRun::LIFETIME, $run->id)->get()) {
            return null;
        }
        $programs = $this->app->make(ProgramRuns::class);
        if ($isOfProgram) {
            // Before the queue has it: the `sync` connection runs it at once.
            $programs->keep($run, $resource->slug(), $action->name, $keys);
        }
        $chunks = $keys === [] ? [[]] : array_chunk($keys, $run->chunkSize);
        $started = $this->started($run, $resource, $action);
        $jobs = array_map(fn (array $part, int $chunk): RunAction => new RunAction(
            $run,
            $chunk,
            $part,
            array_intersect_key($versions, array_flip($part)),
            $sent,
            $own->timeout ?? self::TIMEOUT,
            $started,
        ), $chunks, array_keys($chunks));
        $users = $this->app->make(UserRuns::class);
        $users->follow($run->origin, RunKind::Action, $run->id, $run->label, $run->records, $own?->queue);
        try {
            $batch = Bus::batch($jobs)->name($run->name())->allowFailures()
                ->progress(static fn () => app(RunProgress::class)->tell($run->origin, $run->id))
                ->finally(static function (Batch $batch) use ($run, $started): void {
                    FinishAction::dispatch($run, $batch->cancelled(), $started);
                });
            $dispatched = ($own?->queue === null ? $batch : $batch->onQueue($own->queue))->dispatch();
        } catch (Throwable $failure) {
            $this->release($run);
            $users->forget($run->origin, $run->id);

            throw $failure;
        }
        $programs->follow($run, $dispatched->id);
        $users->batched($run->origin, $run->id, $dispatched->id);

        return $run;
    }

    /**
     * @param  list<string>  $keys
     * @param  array<string>  $versions
     * @param  array<mixed>  $input
     */
    public function run(ActionRun $run, int $chunk, array $keys, array $versions, #[SensitiveParameter] array $input, ?QueuedActionStarted $started): void
    {
        $kept = ChunkOutcome::of($run, $chunk);
        if (! $kept->start($run->isTogether)) {
            return;
        }
        try {
            $this->session->resume($run->origin, function (Resource $resource) use ($run, $keys, $versions, $input, $kept, $started): void {
                if ($started !== null && Cache::add("halogen.queued-run:{$run->id}:started", true, ActionRun::LIFETIME)) {
                    $this->app->make(UserRuns::class)->begin($run->origin, $run->id);
                    Dispatch::event($started);
                }
                if ($resource instanceof PageResource) {
                    $this->app->make(ResourceAccess::class)->authorize($resource, 'viewAny');
                }
                $run->kind === ActionKind::Bulk
                    ? $this->onSelection($run, $resource, $keys, $versions, $input, $kept)
                    : $this->once($run, $resource, $keys[0] ?? null, $versions, $input, $kept);
            });
        } catch (Throwable $failure) {
            $isRefusal = array_any([AuthorizationException::class, ValidationException::class, ModelNotFoundException::class, HttpExceptionInterface::class], fn (string $class): bool => $failure instanceof $class);
            // Of a run that was refused, nothing ran.
            $isRefusal ? $kept->forget() : $kept->fail();

            throw $failure;
        }
    }

    public function finish(ActionRun $run, bool $isCancelled, ?QueuedActionStarted $started): void
    {
        $this->release($run);
        if ($this->app->make(UserRuns::class)->isTold($run->id)) {
            return;
        }
        try {
            $this->session->asUser($run->origin, function (Authenticatable $user) use ($run, $isCancelled, $started): void {
                $gathered = $this->gathered($run, $isCancelled);
                $this->app->make(ProgramRuns::class)->finish($run, $gathered, $isCancelled);
                $outcome = $this->outcome($run, $gathered, $isCancelled);
                $file = self::file($run);
                if ($file !== null) {
                    $actions = $outcome['actions'] ?? [];
                    $outcome['actions'] = [...(is_array($actions) ? $actions : []), $file];
                }
                Notifications::sendNow($user, new StoredNotification($outcome));
                $this->app->make(UserRuns::class)->end($run->origin, $run->id, $outcome);
                if ($started !== null) {
                    self::ended($started, $gathered->succeeded(), match (true) {
                        $isCancelled => QueuedActionEnd::Cancelled,
                        ($outcome['status'] ?? null) === Status::Danger->value => QueuedActionEnd::Failed,
                        default => QueuedActionEnd::Finished,
                    });
                }
            });
        } catch (AuthorizationException) {
            // The user is gone.
        }
        for ($chunk = 0; $chunk < $run->chunks(); $chunk++) {
            ChunkOutcome::of($run, $chunk)->forget();
        }
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function started(ActionRun $run, Resource $resource, BoundAction $action): QueuedActionStarted
    {
        $tenant = $this->app->make(CurrentTenant::class)->get()?->getKey();

        return new QueuedActionStarted(
            $run->id,
            $run->origin->panel,
            is_int($tenant) || is_string($tenant) ? $tenant : null,
            $resource instanceof PageResource ? null : ManagedResource::classOf($resource),
            $resource instanceof PageResource ? $resource->page::class : null,
            $action->name,
            $run->label,
            $run->origin->user,
            $run->records,
        );
    }

    private static function ended(QueuedActionStarted $run, int $succeeded, QueuedActionEnd $end): void
    {
        Dispatch::event(new QueuedActionEnded($run->run, $run->panel, $run->tenant, $run->resource, $run->page, $run->action, $run->label, $run->actor, $run->records, $succeeded, $end));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $keys
     * @param  array<string>  $versions
     * @param  array<mixed>  $input
     */
    private function onSelection(ActionRun $run, Resource $resource, array $keys, array $versions, #[SensitiveParameter] array $input, ChunkOutcome $kept): void
    {
        $this->app->make(ResourceAccess::class)->authorize($resource, 'viewAny');
        $action = $this->app->make(ResourceActions::class)->onSelection($resource, $run->action);
        $values = $this->app->make(ActionForm::class)->withoutPassword($resource, $action, $input);
        $outcome = BulkOutcome::of($action);
        $result = $this->app->make(ActionRunner::class)->onSelection($resource, $action, $keys, $values, $versions, chunk: new QueuedChunk($run->id, $outcome, $kept));
        $result = $result instanceof ActionResult ? $result : null;
        $kept->finish($outcome, $result?->notification?->toArray(), $this->fileOf($run, $action, $result));
    }

    /** @return array<string, mixed>|null */
    private function fileOf(ActionRun $run, BoundAction $action, ?ActionResult $result, ?string $record = null): ?array
    {
        if ($result?->download === null) {
            return null;
        }
        if (! ($action->own()->isDownload ?? false)) {
            throw new LogicException("[{$action->name}] answered with a download: call downloads() in its definition.");
        }
        $files = $this->app->make(ActionFiles::class);
        $offer = $files->offer($files->keep($run->origin, $action, $result->download, $record));

        /** @var array<string, mixed>|null */
        return $offer === null ? null : json_decode(json_encode($offer->toSchema(), JSON_THROW_ON_ERROR), true);
    }

    /**
     * Runs an action on one record or on none, whose refusal is what the user hears of it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string>  $versions
     * @param  array<mixed>  $input
     */
    private function once(ActionRun $run, Resource $resource, ?string $key, array $versions, #[SensitiveParameter] array $input, ChunkOutcome $kept): void
    {
        $actions = $this->app->make(ResourceActions::class);
        $runner = $this->app->make(ActionRunner::class);
        $form = $this->app->make(ActionForm::class);
        $outcome = new BulkOutcome($run->label);
        try {
            if ($key === null) {
                $action = $actions->onResource($resource, $run->action);
                $this->app->make(ResourceAccess::class)->authorizeAction($resource, $action, null);
                $result = $runner->onResource($resource, $action, $form->withoutPassword($resource, $action, $input));
                $kept->finish($outcome, $result?->notification?->toArray(), $this->fileOf($run, $action, $result));

                return;
            }
            $action = $actions->onRecord($resource, $run->action);
            $record = RecordQuery::ofRoute($resource, $key)->firstOrFail();
            // What a refused input says of the record is for whoever may run the action.
            $this->app->make(ResourceAccess::class)->authorizeAction($resource, $action, $record);
            $result = $runner->onRecord($resource, $action, $record, $form->withoutPassword($resource, $action, $input), $versions[$key] ?? null);
            $file = $this->fileOf($run, $action, $result, $run->origin->relation === null ? $key : null);
            $outcome->succeed($key, null);
            $kept->finish($outcome, $result?->notification?->toArray(), $file);
        } catch (Throwable $failure) {
            $reason = $failure instanceof ModelNotFoundException ? Catalog::current()->message('resources.missing') : ActionRunner::reason($failure);

            if ($reason === null) {
                throw $failure;
            }
            if ($reason === '') {
                $reason = Catalog::current()->message($failure instanceof HttpExceptionInterface && $failure->getStatusCode() === 404 ? 'errors.not_found' : 'errors.forbidden');
            }
            if ($key !== null) {
                $outcome->leave(Outcome::Rejected, $key, reason: $reason);
            }
            $kept->finish($outcome, Notification::make($reason)->status(Status::Danger)->toArray());
        }
    }

    /** @return array<string, mixed> What the bell says of the run, in the words of the request that started it. */
    private function outcome(ActionRun $run, BulkOutcome $gathered, bool $isCancelled): array
    {
        $catalog = Catalog::current();
        if ($run->kind !== ActionKind::Bulk) {
            $kept = ChunkOutcome::of($run, 0)->read();
            if ($kept !== null && $kept['isOver'] && ! $kept['hasFailed']) {
                return $kept['toast'] ?? Notification::make($catalog->message('actions.queued.finished', ['label' => $run->label]))->status(Status::Success)->toArray();
            }
            $toast = Notification::make($catalog->message('actions.queued.not_finished', ['label' => $run->label]))->status(Status::Danger);

            return (match (true) {
                $kept === null => $toast->body(self::notRun($isCancelled)),
                $kept['hasFailed'] => $toast,
                default => $toast->body($catalog->message('actions.queued.out_of_time')),
            })->toArray();
        }
        for ($chunk = 0; $chunk < $run->chunks(); $chunk++) {
            $toast = ChunkOutcome::of($run, $chunk)->read()['toast'] ?? null;
            if ($toast !== null) {
                return $toast;
            }
        }

        return $gathered->toast()->toArray();
    }

    /** @return array<string, mixed>|null */
    private static function file(ActionRun $run): ?array
    {
        for ($chunk = 0; $chunk < $run->chunks(); $chunk++) {
            $file = ChunkOutcome::of($run, $chunk)->read()['file'] ?? null;
            if ($file !== null) {
                return $file;
            }
        }

        return null;
    }

    private static function notRun(bool $isCancelled): string
    {
        return Catalog::current()->message($isCancelled ? 'actions.queued.cancelled' : 'actions.queued.not_run');
    }

    /** What the run did with each record. One that no job told of has no key. */
    private function gathered(ActionRun $run, bool $isCancelled): BulkOutcome
    {
        $outcome = new BulkOutcome($run->label, $run->successTitle, $run->failureTitle);
        for ($chunk = 0; $chunk < $run->chunks(); $chunk++) {
            $kept = ChunkOutcome::of($run, $chunk)->read();
            if ($kept !== null && $kept['outcomes'] !== null) {
                $outcome->add($kept['outcomes']);
            }
            $ran = $kept['outcomes'] ?? ['succeeded' => [], 'left' => []];
            $left = $run->recordsOf($chunk) - count($ran['succeeded']) - count($ran['left']);
            // Those that ran as the worker stopped: one record, or all of them where one transaction held them.
            $stopped = match (true) {
                $run->kind !== ActionKind::Bulk && ($kept['hasFailed'] ?? false) => $left,
                $kept === null, $kept['hasFailed'] => 0,
                $kept['isTogether'] => $left,
                default => $kept['running'] === null ? 0 : 1,
            };
            $reason = match (true) {
                $kept === null => self::notRun($isCancelled),
                $kept['hasFailed'] => null,
                default => Catalog::current()->message('actions.queued.out_of_time'),
            };
            for ($record = 0; $record < $left; $record++) {
                $outcome->leave($record < $stopped ? Outcome::Failed : Outcome::NotAttempted, '', reason: $reason);
            }
        }

        return $outcome;
    }

    private function release(ActionRun $run): void
    {
        if ($run->isExclusive) {
            Cache::restoreLock($run->lock(), $run->id)->release();
        }
    }
}
