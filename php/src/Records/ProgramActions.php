<?php

declare(strict_types=1);

namespace Halogen\Records;

use Closure;
use Halogen\Action\ActionKind;
use Halogen\Action\ActionResult;
use Halogen\Action\BoundAction;
use Halogen\Action\Input;
use Halogen\Action\ResourceAction;
use Halogen\Ai\Program;
use Halogen\Ai\ProgramOperation;
use Halogen\Files\HoldsFiles;
use Halogen\Form\Field;
use Halogen\Form\FormTree;
use Halogen\Http\ActionForm;
use Halogen\Http\ActionRunner;
use Halogen\Http\ActionThrottle;
use Halogen\Http\BulkOutcome;
use Halogen\Http\ListRecords;
use Halogen\Http\ModalInput;
use Halogen\Http\PageResource;
use Halogen\Http\RecordForm;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\Undos;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Runs\ActionQueue;
use Halogen\Runs\ActionRun;
use Halogen\Schema\Absent;
use Halogen\Schema\ActionRunResult;
use Halogen\Schema\AiScope;
use Halogen\Schema\Operation;
use Halogen\Schema\Outcome;
use Halogen\Schema\RecordOutcome;
use Halogen\Tenancy\Subscription;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\ValidationException;
use LogicException;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;
use Symfony\Component\HttpKernel\Exception\HttpException;

/**
 * Runs the actions that a resource or the panel opens to programs, as the panel's pages run them.
 *
 * @internal
 */
final readonly class ProgramActions
{
    public function __construct(
        private PanelResources $resources,
        private ProgramGate $gate,
        private ProgramRecords $records,
        private ResourceAccess $access,
        private ResourceActions $actions,
        private ActionRunner $runner,
        private ActionThrottle $throttle,
        private ActionForm $form,
        private ActionQueue $queue,
        private Subscription $subscription,
        private Undos $undos,
    ) {}

    /**
     * The actions that a resource opens, by name.
     *
     * @return array<string, BoundAction>
     */
    public function opened(Exposed $at): array
    {
        $opened = [];
        foreach ($at->access->actions as $class) {
            $action = $this->actions->opened($at->resource, $class);
            if ($action !== null) {
                $opened[$action->name] = $action;
            }
        }

        return $opened;
    }

    /**
     * @param  Closure(): Selection  $selection  Read once the token and the policy let the program run the action.
     * @param  Closure(): array<string, mixed>  $input
     * @param  Closure(string): (string|null)  $versionOf  The version of a record that the program ran it over, by the record's key. Null for any.
     * @param  ShownRun|null  $shown  Takes the toast with the run's undo.
     *
     * @throws StaleVersion
     * @throws ValidationException Under `selection` and `input`.
     */
    public function ready(Exposed $at, string $name, Closure $selection, Closure $input, Closure $versionOf, ?ShownRun $shown = null): ReadyRun
    {
        $this->gate->open($at, ProgramOperation::Run);
        $action = $this->opened($at)[$name] ?? abort(404);
        $this->gate->authorize($at, ProgramOperation::Run);
        $selected = Invalid::under('selection', $selection);
        $this->checkTarget($at, $action, $selected);
        $input = $input();

        return $action->kind === ActionKind::Bulk
            ? $this->onSelection($at, $action, $selected, $input, $versionOf, $shown)
            : $this->once($at, $action, $selected, $input, $versionOf, $shown);
    }

    /**
     * Runs an action that no resource has, and that the caller's server opens.
     *
     * @param  list<class-string<ResourceAction<*, *>>>  $open
     * @param  Closure(): array<string, mixed>  $input
     */
    public function ofPanel(Program $program, array $open, string $name, Closure $input): mixed
    {
        $ran = $this->readyOfPanel($program, $open, $name, $input)->run();

        return $ran instanceof ActionRunResult ? $ran->data : null;
    }

    /**
     * @param  list<class-string<ResourceAction<*, *>>>  $open
     * @param  Closure(): array<string, mixed>  $input
     */
    public function readyOfPanel(Program $program, array $open, string $name, Closure $input): ReadyRun
    {
        [$page, $action] = $this->openedOfPanel($open)[$name] ?? abort(404);
        if (! $program->grant->covers(AiScope::Actions, null)) {
            throw new InsufficientScope(AiScope::Actions->value);
        }
        $this->subscription->authorize($page);
        $this->access->authorize($page, 'viewAny');
        $this->access->authorizeAction($page, $action, null);
        $this->refuseWhatPagesTake($page, $action);
        $input = $input();

        return new ReadyRun($action, [], [], fn (): ModalInput => $this->input($page, $action, $input), function () use ($page, $action, $input): ActionRunResult {
            $this->throttle->attempt($page, $action);
            $data = Invalid::under('input', fn (): mixed => $this->answer($action, $this->runner->onResource($page, $action, $this->input($page, $action, $input)))?->data);

            return new ActionRunResult($data, []);
        });
    }

    /**
     * The panel's actions of these classes, each with the page that has it, by name.
     *
     * @param  list<class-string<ResourceAction<*, *>>>  $open
     * @return array<string, array{PageResource, BoundAction}>
     */
    public function openedOfPanel(array $open): array
    {
        $opened = [];
        foreach ($open as $class) {
            foreach ($this->resources->withMenu() as $page) {
                $action = $this->actions->opened($page, $class);
                if ($action !== null) {
                    $opened[$action->name] ??= [$page, $action];
                }
            }
        }

        return $opened;
    }

    private function checkTarget(Exposed $at, BoundAction $action, Selection $selected): void
    {
        $isEmpty = $selected->isEmpty() && in_array($action->kind, [ActionKind::Bulk, ActionKind::Record], true);
        $fits = match ($action->kind) {
            ActionKind::Bulk => $selected->isSent,
            ActionKind::Record => $selected->matching === null && count($selected->keys) === 1,
            default => ! $selected->isSent,
        };
        if ($isEmpty || ! $fits) {
            $this->refuse($at, $action, $isEmpty ? NothingToRunOn::nothingSelected($action->kind) : NothingToRunOn::misdirected($action->kind));
        }
    }

    /** What an action runs on is nothing to a user who can't run it. */
    private function refuse(Exposed $at, BoundAction $action, NothingToRunOn $problem): never
    {
        throw $this->access->mayRunAction($at->resource, $action) ? $problem : new AuthorizationException;
    }

    /**
     * @param  array<string, mixed>  $input
     * @param  Closure(string): (string|null)  $versionOf
     */
    private function once(Exposed $at, BoundAction $action, Selection $selected, array $input, Closure $versionOf, ?ShownRun $shown): ReadyRun
    {
        $key = $selected->keys[0] ?? null;
        $record = $key === null ? null : $this->records->find($at, $key);
        if ($record !== null) {
            $this->access->authorize($at->resource, 'view', $record);
        }
        $this->access->authorizeAction($at->resource, $action, $record);
        $this->refuseWhatPagesTake($at->resource, $action);
        $version = null;
        if ($record !== null && $action->isVersioned() && $at->isVersioned()) {
            $version = $versionOf(ProgramRecords::key($record));
            if ($version !== null && $version !== (string) $this->records->version($at, $record)) {
                throw new StaleVersion($at, $record);
            }
        }
        $keys = $record === null ? [] : [ProgramRecords::key($record)];
        $versions = $version === null ? [] : [$keys[0] => $version];

        return new ReadyRun($action, $keys, $versions, fn (): ModalInput => $this->input($at->resource, $action, $input), function () use ($at, $action, $record, $keys, $input, $version, $versions, $shown): ActionRunResult|string {
            $this->throttle->attempt($at->resource, $action, $record);

            return $action->own()?->isQueued ? $this->queued($at, $action, $keys, $input, $versions) : $this->now($at, $action, $record, $keys, $input, $version, $shown);
        });
    }

    /**
     * @param  list<string>  $keys
     * @param  array<string, mixed>  $input
     */
    private function now(Exposed $at, BoundAction $action, ?Model $record, array $keys, array $input, ?string $version, ?ShownRun $shown): ActionRunResult
    {
        $undo = $shown === null ? null : $action->undoLog();
        $result = Invalid::under('input', function () use ($at, $action, $record, $keys, $input, $version, $undo): ?ActionResult {
            $values = $this->input($at->resource, $action, $input);
            try {
                return $this->answer($action, $record === null
                    ? $this->runner->onResource($at->resource, $action, $values)
                    : $this->runner->onRecord($at->resource, $action, $record, $values, $version, $undo));
            } catch (ConflictHttpException $conflict) {
                $found = $version === null ? null : $this->records->find($at, $keys[0]);
                throw $found !== null && (string) $this->records->version($at, $found) !== $version ? new StaleVersion($at, $found) : $conflict;
            }
        });
        $toast = $result?->notification;
        $shown?->offer($toast, fn (): ?Notification => match (true) {
            $result?->undo !== null && $record !== null => $this->undos->offerAction($at->resource, $toast, $result->undo, $record),
            $undo !== null => $this->undos->offer($at->resource, $toast, $undo, isOfOne: true),
            default => $toast,
        });

        return new ActionRunResult($result?->data, array_map(fn (string $key): RecordOutcome => new RecordOutcome($key, Outcome::Succeeded), $keys));
    }

    /**
     * @param  array<string, mixed>  $input
     * @param  Closure(string): (string|null)  $versionOf
     */
    private function onSelection(Exposed $at, BoundAction $action, Selection $selected, array $input, Closure $versionOf, ?ShownRun $shown): ReadyRun
    {
        $this->refuseWhatPagesTake($at->resource, $action);
        $isQueued = $action->own()->isQueued ?? false;
        $most = $isQueued ? ActionQueue::MAX_RECORDS : $at->resource->resolveTable()->maxSelectableRecords;
        $isVersioned = $action->isVersioned() && $at->isVersioned();
        $keys = $selected->keys;
        if ($selected->matching !== null) {
            if ($isVersioned) {
                throw ValidationException::withMessages(['selection' => 'This action needs the version of each record: name their keys.']);
            }
            $keys = Invalid::under('selection', function () use ($at, $selected, $most): array {
                [$listed, $table, $asked] = $this->records->asked($at, (array) $selected->matching, '');

                return ListRecords::keys($listed->resource, $table, $asked, $selected->except, $most);
            }, []);
        }
        if ($keys === []) {
            $this->refuse($at, $action, NothingToRunOn::nothingSelected($action->kind));
        }
        if (count($keys) > $most) {
            throw ValidationException::withMessages(['selection' => "The selection holds more than {$most} records."]);
        }
        $versions = $isVersioned ? array_filter(array_combine($keys, array_map($versionOf, $keys)), is_string(...)) : [];
        $values = fn (): Input => $this->form->input($at->resource, $action, $this->taken($at->resource, $action, $input));

        return new ReadyRun($action, $keys, $versions, $values, function () use ($at, $action, $keys, $input, $versions, $values, $isQueued, $shown): ActionRunResult|string {
            $this->throttle->attempt($at->resource, $action);

            return $isQueued ? $this->queued($at, $action, $keys, $input, $versions) : $this->onEach($at, $action, $keys, $values, $versions, $shown);
        });
    }

    /**
     * @param  list<string>  $keys
     * @param  Closure(): Input  $input
     * @param  array<string>  $versions
     */
    private function onEach(Exposed $at, BoundAction $action, array $keys, Closure $input, array $versions, ?ShownRun $shown): ActionRunResult
    {
        $outcome = BulkOutcome::of($action);
        $undo = $shown === null ? null : $action->undoLog();
        $result = Invalid::under('input', fn (): BulkOutcome|ActionResult => $this->runner->onSelection($at->resource, $action, $keys, $input(), $versions, $undo, outcome: $outcome));
        $toast = $result instanceof ActionResult ? $result->notification : $outcome->toast();
        $shown?->offer($toast, fn (): ?Notification => $undo === null ? $toast : $this->undos->offer($at->resource, $toast, $undo));

        return new ActionRunResult($result instanceof ActionResult ? $this->answer($action, $result)?->data : null, self::outcomes($outcome->toArray(), $keys, self::showsTitles($at, $this->gate)));
    }

    /**
     * @param  list<string>  $keys
     * @param  array<string, mixed>  $input
     * @param  array<string>  $versions
     */
    private function queued(Exposed $at, BoundAction $action, array $keys, array $input, array $versions): string
    {
        $run = Invalid::under('input', fn (): ?ActionRun => $this->queue->dispatch($at->resource, $action, $keys, $this->taken($at->resource, $action, $input), $versions, isOfProgram: true)) ?? throw new ConflictHttpException('The action is running already, and runs once at a time.');

        return $run->id;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $input
     * @return array<string, mixed>
     *
     * @throws ValidationException
     */
    private function taken(Resource $resource, BoundAction $action, array $input): array
    {
        ProgramRecords::refuseUnknown($input, array_map(fn (Field $field): string => $field->name(), $this->form->fields($resource, $action)), '');

        return $input;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<string, mixed>  $input
     */
    private function input(Resource $resource, BoundAction $action, array $input): ModalInput
    {
        return $this->form->submitted($resource, $action, $this->taken($resource, $action, $input));
    }

    /**
     * Of a password, a file that comes in and a file that goes out, only the panel's pages take care.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function refuseWhatPagesTake(Resource $resource, BoundAction $action): void
    {
        $own = $action->own();
        $fields = $this->form->fields($resource, $action);
        if ($own?->isPasswordConfirmed || array_any($fields, RecordForm::isCurrentPassword(...))) {
            throw new HttpException(423, 'This action asks for the user\'s password, which only the panel\'s pages take: run it there.');
        }
        if ($own?->isDownload) {
            throw new HttpException(406, 'This action answers with a file, which only the panel\'s pages download: run it there.');
        }
        if (array_any(iterator_to_array(FormTree::declared($fields), false), fn (Field $field): bool => $field instanceof HoldsFiles && $field->takesFiles() && $field->requiresOn(Operation::Create))) {
            throw new HttpException(406, 'This action takes a file, which only the panel\'s pages upload: run it there.');
        }
    }

    private function answer(BoundAction $action, ?ActionResult $result): ?ActionResult
    {
        return $result?->download === null ? $result : throw new LogicException("[{$action->name}] answered with a download: call downloads() in its definition.");
    }

    /** Whether an outcome names its records, whose titles the resource's own columns make. */
    public static function showsTitles(Exposed $at, ProgramGate $gate): bool
    {
        return $at->representation() === null && $gate->reads($at, null);
    }

    /**
     * What a run did with each record, in the order that the program named them.
     *
     * @param  array{succeeded: list<array{key: string, title: string|null}>, left: list<array{key: string, outcome: string, reason: string|null, title: string|null}>}  $outcomes
     * @param  list<string>|null  $keys
     * @return list<RecordOutcome>
     */
    public static function outcomes(array $outcomes, ?array $keys, bool $showsTitles): array
    {
        $of = fn (string $key, Outcome $outcome, ?string $title, ?string $reason = null): RecordOutcome => new RecordOutcome($key, $outcome, $reason ?? Absent::Property, $showsTitles && $title !== null ? $title : Absent::Property);
        $told = [
            ...array_map(fn (array $one): RecordOutcome => $of($one['key'], Outcome::Succeeded, $one['title']), $outcomes['succeeded']),
            ...array_map(fn (array $one): RecordOutcome => $of($one['key'], Outcome::from($one['outcome']), $one['title'], $one['reason']), $outcomes['left']),
        ];
        if ($keys !== null) {
            $places = array_flip($keys);
            usort($told, fn (RecordOutcome $one, RecordOutcome $other): int => ($places[$one->key] ?? 0) <=> ($places[$other->key] ?? 0));
        }

        return $told;
    }
}
