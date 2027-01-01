<?php

declare(strict_types=1);

namespace Halogen\Records;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\BuiltinAction;
use Halogen\Action\BulkAction;
use Halogen\Action\BulkCollectionAction;
use Halogen\Action\ResourceAction;
use Halogen\Ai\Grant;
use Halogen\Ai\Program;
use Halogen\Ai\ProgramAccess;
use Halogen\Ai\ProgramProblems;
use Halogen\Ai\Tools\Seals;
use Halogen\Api\ApiAccess;
use Halogen\CurrentPanel;
use Halogen\Http\Catalog;
use Halogen\Http\NestedResources;
use Halogen\Http\ResourceActions;
use Halogen\PanelResources;
use Halogen\Panels;
use Halogen\Resource;
use Halogen\Runs\ProgramRuns;
use Halogen\Schema\Absent;
use Halogen\Schema\AiScope;
use Halogen\Schema\RecordOutcome;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Transfers\PanelSession;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Validation\ValidationException;
use LogicException;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/**
 * The records of a resource as one user reaches them, for the application's own code, such as a command, a job or a webhook.
 *
 * Each call asks the policies, keeps to the resource's query and to the open tenant, and shows and takes what the user sees.
 * A write checks the form's rules and runs the resource's hooks. A call refuses with the exception that the panel's page
 * answers: a record that the user doesn't reach is a 404, and one that changed since the `$version` that the call names a
 * `ConflictHttpException`.
 *
 * @template TModel of Model
 */
final readonly class UserRecords
{
    /**
     * @param  class-string<\Halogen\Resource<TModel>>  $resource
     */
    private function __construct(private string $resource, private Authenticatable&Model $user, private string $panel, private ?Model $parent) {}

    /**
     * @template TRecord of Model
     *
     * @param  class-string<\Halogen\Resource<TRecord>>  $resource
     * @param  string|null  $panel  The ID of the panel. Inside one, that panel unless given.
     * @param  Model|null  $parent  The record that a nested resource's records belong to.
     * @return self<TRecord>
     */
    public static function of(string $resource, Authenticatable&Model $user, ?string $panel = null, ?Model $parent = null): self
    {
        return new self($resource, $user, $panel ?? CurrentPanel::id() ?? throw new LogicException('Outside a panel, name the one that has the records: `UserRecords::of('.class_basename($resource).'::class, $user, panel: \'admin\')`.'), $parent);
    }

    /**
     * A page of the list, up to 50 records.
     *
     * @param  array<string, mixed>  $filters  By name.
     * @param  string|null  $sort  The columns, with a comma between two and a `-` before one in descending order.
     * @param  string|null  $cursor  The `next` of the page before, which holds the rest of the query, so it goes alone.
     *
     * @throws AuthorizationException
     * @throws ValidationException Under the name of what the list doesn't offer.
     */
    public function list(?string $search = null, array $filters = [], ?string $sort = null, ?string $tab = null, ?string $lens = null, ?int $perPage = null, ?string $cursor = null): RecordList
    {
        $asked = array_filter(['search' => $search, 'filter' => $filters, 'sort' => $sort, 'tab' => $tab, 'lens' => $lens, 'per_page' => $perPage], fn (mixed $part): bool => $part !== null && $part !== []);

        return $this->reach(function (Exposed $at, ProgramRecords $records, Program $program) use ($asked, $cursor): RecordList {
            $list = $at->resource->path();
            $seals = app(Seals::class, ['program' => $program]);
            if ($cursor !== null) {
                $asked = ($asked === [] ? $seals->queryOf($list, $cursor) : null)
                    ?? throw ValidationException::withMessages(['cursor' => 'The cursor has expired, is of another list, or came with the rest of a query.']);
            }
            $listed = $records->listed($at, $asked, $list, isCounted: true);

            return new RecordList(
                array_map(fn (array $row): RecordValues => self::values($at, $records, ...$row), $listed->rows),
                $listed->count[0],
                $listed->count[1],
                $seals->cursor($list, $asked, $listed->pagination),
            );
        });
    }

    /**
     * What the View page shows of the record, or the edit page of a resource without one.
     *
     * @throws AuthorizationException
     */
    public function read(Model|int|string $record): RecordValues
    {
        return $this->reach(function (Exposed $at, ProgramRecords $records) use ($record): RecordValues {
            $found = $records->find($at, self::key($record));

            return self::values($at, $records, $found, $records->read($at, $found));
        });
    }

    /**
     * @param  array<string, mixed>  $values  By the form's fields. Only the panel's pages send a file.
     * @return TModel
     *
     * @throws AuthorizationException
     * @throws ValidationException
     */
    public function create(array $values): Model
    {
        /** @var TModel */
        return $this->reach(fn (Exposed $at, ProgramRecords $records): Model => $records->create($at, $values));
    }

    /**
     * Refuses what `create()` would, and creates nothing.
     *
     * @param  array<string, mixed>  $values
     *
     * @throws AuthorizationException
     * @throws ValidationException
     */
    public function checkCreate(array $values): void
    {
        $this->reach(fn (Exposed $at, ProgramRecords $records): WritePreview => $records->checkCreate($at, $values));
    }

    /**
     * Saves the fields that the values name and leaves the others as they are.
     *
     * @param  array<string, mixed>  $values
     * @param  int|string|null  $version  The one that `read()` gave. Without it, the save goes over whatever came before.
     * @return TModel
     *
     * @throws AuthorizationException
     * @throws ValidationException
     */
    public function update(Model|int|string $record, array $values, int|string|null $version = null): Model
    {
        /** @var TModel */
        return $this->reach(fn (Exposed $at, ProgramRecords $records): Model => $records->update($at, $records->find($at, self::key($record)), $values, self::matching($version)));
    }

    /**
     * Refuses what `update()` would, and saves nothing.
     *
     * @param  array<string, mixed>  $values
     *
     * @throws AuthorizationException
     * @throws ValidationException
     */
    public function checkUpdate(Model|int|string $record, array $values, int|string|null $version = null): void
    {
        $this->reach(fn (Exposed $at, ProgramRecords $records): WritePreview => $records->checkUpdate($at, $records->find($at, self::key($record)), $values, self::matching($version)));
    }

    /** @throws AuthorizationException */
    public function delete(Model|int|string $record, int|string|null $version = null): void
    {
        $this->reach(fn (Exposed $at, ProgramRecords $records) => $records->delete($at, $records->find($at, self::key($record)), self::matching($version)));
    }

    /**
     * Refuses what `delete()` would, and deletes nothing.
     *
     * @throws AuthorizationException
     */
    public function checkDelete(Model|int|string $record, int|string|null $version = null): void
    {
        $this->reach(fn (Exposed $at, ProgramRecords $records) => $records->checkDelete($at, $records->find($at, self::key($record)), self::matching($version)));
    }

    /**
     * Runs an action that the resource places on its list or its pages. A bulk action leaves out a record that the user may
     * not run it on, and its outcome says why. Only the panel's pages run one that asks for a password, that takes a
     * file, that downloads one without the queue, or that `reveals()` values.
     *
     * @param  class-string<Action<*, *>|ResourceAction<*, *>|BulkAction<*, *>|BulkCollectionAction<*, *>|BuiltinAction>  $action
     * @param  array<Model|int|string>  $records  One for an action of a record, and none for one that runs on no record.
     * @param  array<string, mixed>  $input  By the fields of its modal.
     * @param  int|string|null  $version  The record's, for an action that `requiresVersion()`.
     *
     * @throws AuthorizationException
     * @throws ValidationException
     */
    public function run(string $action, array $records = [], array $input = [], int|string|null $version = null): RunResult
    {
        return $this->ready($action, $records, $input, $version, function (ReadyRun $ready): RunResult {
            $ran = $ready->run();

            return is_string($ran)
                ? new RunResult([], batch: app(ProgramRuns::class)->batch($ran)?->id)
                : new RunResult(array_map(fn (RecordOutcome $one): RunOutcome => new RunOutcome($one->key, $one->outcome, $one->reason === Absent::Property ? null : $one->reason), $ran->records), $ran->data);
        });
    }

    /**
     * Refuses the call that `run()` would, and runs nothing.
     *
     * @param  class-string<Action<*, *>|ResourceAction<*, *>|BulkAction<*, *>|BulkCollectionAction<*, *>|BuiltinAction>  $action
     * @param  array<Model|int|string>  $records
     * @param  array<string, mixed>  $input
     *
     * @throws AuthorizationException
     * @throws ValidationException
     */
    public function checkRun(string $action, array $records = [], array $input = [], int|string|null $version = null): void
    {
        $this->ready($action, $records, $input, $version, fn (ReadyRun $ready) => $ready->check());
    }

    /**
     * @template TResult
     *
     * @param  class-string  $class
     * @param  array<Model|int|string>  $on
     * @param  array<string, mixed>  $input
     * @param  Closure(ReadyRun): TResult  $go
     * @return TResult
     */
    private function ready(string $class, array $on, array $input, int|string|null $version, Closure $go): mixed
    {
        return $this->reach(function (Exposed $at, ProgramRecords $records, Program $program) use ($class, $on, $input, $version, $go): mixed {
            $action = app(ResourceActions::class)->opened($at->resource, $class) ?? abort(404);
            if (! ProgramProblems::runs($action)) {
                throw new LogicException("Only the panel's pages run {$class}.");
            }
            /** @var class-string<Action<*, *>> $class */
            $at = new Exposed($at->resource, ApiAccess::none()->action($class), $program);
            $selection = new Selection(array_values(array_unique(array_map(self::key(...), $on))), isSent: $on !== []);

            return Invalid::without('input', fn (): mixed => $go(app(ProgramActions::class)->ready($at, $action->name, fn (): Selection => $selection, fn (): array => $input, fn (): ?string => $version === null ? null : (string) $version)));
        });
    }

    /**
     * @template TResult
     *
     * @param  Closure(Exposed, ProgramRecords, Program): TResult  $call
     * @return TResult
     */
    private function reach(Closure $call): mixed
    {
        $panel = app(Panels::class)->get($this->panel);
        $tenant = app(CurrentTenant::class)->get();
        // Another panel may have none, or others.
        $tenant = $panel->tenant !== null && $tenant instanceof $panel->tenant ? $tenant : null;

        return app(PanelSession::class)->within($panel, app()->getLocale(), function () use ($panel, $tenant, $call): mixed {
            Auth::guard($panel->guard)->setUser($this->user);
            app(CurrentTenant::class)->set($tenant);
            // The boot and the panel's own requests check what it declares, and a command may make a thousand calls.
            app()->instance(PanelResources::class, app(PanelResources::class, ['checks' => false]));
            $program = new Program($this->user, Grant::make(...AiScope::cases()), 'code', '', '');
            try {
                return $call(new Exposed($this->reached(), self::everything(), $program), app(ProgramRecords::class), $program);
            } catch (StaleVersion $stale) {
                throw new ConflictHttpException(Catalog::current()->message('actions.changed_since_opened', ['label' => $stale->at->resource->modelLabel()]), $stale);
            }
        });
    }

    /** @return \Halogen\Resource<Model> */
    private function reached(): Resource
    {
        $resources = app(PanelResources::class);
        $resource = $resources->get($this->resource);
        if ($this->parent !== null) {
            return $resources->get($resources->bind(app(NestedResources::class)->under($resource, self::key($this->parent))));
        }
        $holder = $resource->parentResource();

        return $holder === null ? $resource : throw new LogicException("The records of {$this->resource} belong to one of ".$holder::class.': name it with `parent:`.');
    }

    private static function everything(): ProgramAccess
    {
        return ApiAccess::read()->create()->update()->delete();
    }

    /** @param array<string, mixed> $attributes */
    private static function values(Exposed $at, ProgramRecords $records, Model $record, array $attributes): RecordValues
    {
        return new RecordValues(ProgramRecords::key($record), $records->title($at, $record), $attributes, $records->version($at, $record));
    }

    private static function key(Model|int|string $record): string
    {
        return $record instanceof Model ? ProgramRecords::key($record) : (string) $record;
    }

    /** @return (Closure(int|string|null): bool)|null */
    private static function matching(int|string|null $version): ?Closure
    {
        return $version === null ? null : fn (int|string|null $stored): bool => $stored === null || (string) $stored === (string) $version;
    }
}
