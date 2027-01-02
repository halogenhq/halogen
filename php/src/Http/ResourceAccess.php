<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Accounts\Impersonation;
use Halogen\Action\Action;
use Halogen\Action\BoundAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ExportAction;
use Halogen\Action\ExportBulkAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\FormAction;
use Halogen\Action\ImpersonateAction;
use Halogen\Action\ImportAction;
use Halogen\Action\Item;
use Halogen\Action\LinkAction;
use Halogen\Action\Page as HeaderPage;
use Halogen\Action\PageAction;
use Halogen\Action\RestoreAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Action\UrlAction;
use Halogen\Authorization\AbilityNames;
use Halogen\Eloquent\Trash;
use Halogen\Entries\ShownInfolist;
use Halogen\Export\Exporter;
use Halogen\Form\Field;
use Halogen\Form\ShownForm;
use Halogen\HookComponent;
use Halogen\Imports\Importer;
use Halogen\Navigation\MenuItem;
use Halogen\Navigation\NavigationItem;
use Halogen\Page;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\EntryAction;
use Halogen\Schema\FormAction as Schema;
use Halogen\Schema\SectionAction;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\Lens;
use Halogen\Table\Tab;
use Halogen\Table\Table;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\Subscription;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Auth\Access\Response;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Str;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/**
 * What the model's policy lets the user do. A model without a policy, or a policy without the method, lets them do nothing.
 *
 * @internal
 */
#[Scoped]
final readonly class ResourceAccess
{
    /** @param bool $isOpen Whether what the policy decides for each record shows without one. */
    public function __construct(private Gate $gate, private Answers $answers, private ?Subscription $subscription, private bool $isOpen = false) {}

    /** What the code declares, before any policy narrows it. */
    public static function open(Gate $gate): self
    {
        $open = $gate->forUser(null);
        $open->before(fn (?Authenticatable $user): bool => true);

        return new self($open, new Answers($open, app(CurrentTenant::class), new AbilityNames($open), isHooked: false), null, isOpen: true);
    }

    /** @param Resource<*> $resource */
    public function inspect(Resource $resource, string $ability, ?Model $record = null): Response
    {
        $resource = $resource instanceof SourceResource ? $resource->page : $resource;
        if ($this->isGuest() && ! $this->admitsGuest($resource, $ability)) {
            return Response::deny();
        }
        if ($resource instanceof PageResource) {
            $asked = $resource->abilityFor($ability);
            $record = $resource->parentRecord();
            $holder = $resource->parentResource();

            if ($record === null || $holder === null) {
                // Whether the user may open a page with a value is a question of each of its URLs.
                return $resource->hasValues() && $resource->values() === [] && ! $this->isOpen
                    ? Response::deny()
                    : $this->answers->inspect($asked, self::subject($resource, null));
            }
            $answer = $this->ofRecord($holder, $record, $asked);
            $locked = $ability === 'update' && $answer->allowed() ? $holder->formLocked($record) : null;

            return $locked === null ? $answer : Response::deny($locked);
        }
        if ($ability === 'create' && ! $resource->hasCreatePage()) {
            return Response::denyAsNotFound();
        }

        return $this->answers->inspect($this->deciding($resource, $ability), $record ?? $resource->model());
    }

    /**
     * The policy's method that answers, which `update` does for a policy without `view`, and a lens's own for a user who
     * lists the records.
     *
     * @param  Resource<*>  $resource
     */
    private function deciding(Resource $resource, string $ability): string
    {
        $own = $ability === 'viewAny' ? $resource->lens()?->ability : null;
        if ($own !== null && $this->answers->inspect($ability, $resource->model())->allowed()) {
            return $own;
        }

        return $ability === 'view' && ! $this->declaresView($resource) ? 'update' : $ability;
    }

    /**
     * Whether the policy itself says who views a record.
     *
     * @param  Resource<*>  $resource
     */
    public function declaresView(Resource $resource): bool
    {
        return $this->hasMethod($resource->model(), 'view');
    }

    /** Whether nobody has logged in. */
    public function isGuest(): bool
    {
        return ! $this->isOpen && Auth::user() === null;
    }

    /**
     * Whether the policy answers a guest, who lists and views records alone. A store reads its records for a user.
     *
     * @param  Resource<*>  $resource
     */
    public function admitsGuest(Resource $resource, string $ability): bool
    {
        return in_array($ability, ['viewAny', 'view'], true) && ! $resource instanceof PageResource && $resource->recordStore() === null
            && (new AbilityNames($this->gate))->takesGuest($ability, $resource->model());
    }

    /**
     * What a page of the record asks for, beside the record's `view`.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    private function ofRecord(Resource $resource, Model $record, string $asked): Response
    {
        $view = $this->inspect($resource, 'view', $record);

        return $view->denied() || $asked === 'view' ? $view : $this->answers->inspect($asked, $record);
    }

    /** @param Resource<*> $resource */
    public function allows(Resource $resource, string $ability, ?Model $record = null): bool
    {
        return $this->inspect($resource, $ability, $record)->allowed();
    }

    /**
     * Whether the user may open the record's View or edit page, which the resource may leave out.
     *
     * @param  Resource<*>  $resource
     */
    public function opens(Resource $resource, HeaderPage $page, Model $record): bool
    {
        return $page === HeaderPage::Edit
            ? $resource->hasEditPage() && $this->allows($resource, 'update', $record)
            : $resource->hasViewPage() && $this->allows($resource, 'view', $record);
    }

    /**
     * Whether the user may view the record, or else change it, on a page or not. A nested resource's is under its
     * parent's, whose policy answers first.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function reaches(Resource $resource, Model $record): bool
    {
        return $this->reachesParent($resource, $record) && ($this->allows($resource, 'view', $record) || $this->allows($resource, 'update', $record));
    }

    /**
     * Whether another page may show the resource's records: the user lists them, and the tenant has paid for them.
     *
     * @param  Resource<*>  $resource
     */
    public function shares(Resource $resource): bool
    {
        return $this->allows($resource, 'viewAny') && ($this->subscription?->opens($resource) ?? true);
    }

    /**
     * Refuses what `shares()` does.
     *
     * @param  Resource<*>  $resource
     */
    public function authorizeShared(Resource $resource): void
    {
        $this->authorize($resource, 'viewAny');
        $this->subscription?->authorize($resource);
    }

    /**
     * Whether the user may view the record that a nested resource's is under, as each of its pages asks. Any other has none.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function reachesParent(Resource $resource, Model $record): bool
    {
        $parents = $resource->parentResource();
        if ($parents === null) {
            return true;
        }
        $parent = $resource->parentOf($record);

        return $parent !== null && $this->allows($parents, 'view', $parent);
    }

    /** @param Resource<*> $resource */
    public function authorize(Resource $resource, string $ability, ?Model $record = null): void
    {
        $answer = $this->inspect($resource, $ability, $record);
        if ($answer->denied() && ! $this->isGuest() && ! $resource instanceof PageResource && ! $resource instanceof SourceResource) {
            throw new ResourceRefusal($answer, $resource, $this->deciding($resource, $ability));
        }
        $answer->authorize();
    }

    /**
     * The resource's table, without what changes a record for a user whom it is read-only for.
     *
     * @param  Resource<*>  $resource
     */
    public function table(Resource $resource): Table
    {
        $table = $resource->resolveTable();
        // A boot and a job have no user either, and place the actions.
        if (request()->attributes->getBoolean(GuestAccess::class)) {
            return $table->forGuests();
        }

        return ! $this->isOpen && $table->readOnlyAbility !== null && $this->answers->restricts($table->readOnlyAbility, self::subject($resource, null)) ? $table->readOnly() : $table;
    }

    /**
     * Whether the user reads the resource's table without its actions, for one that isn't a guest.
     *
     * @param  Resource<*>  $resource
     */
    public function isReadOnly(Resource $resource): bool
    {
        return ! $this->isGuest() && $this->table($resource)->isReadOnly;
    }

    /**
     * Whether the user sees a field or a column. Without a record, one that its policy decides for each record stays out.
     *
     * @param  Resource<*>  $resource
     */
    public function shows(Resource $resource, Field|Column $item, ?Model $record): bool
    {
        return ! $resource->withholds($item->name(), $item->column) && array_all(self::abilities($item), fn (string $ability): bool => $this->lets($resource, $ability, $record));
    }

    /**
     * Whether the user sees the filter or the tab, whose ability takes no record.
     *
     * @param  Resource<*>  $resource
     */
    public function offers(Resource $resource, Filter|Tab $part): bool
    {
        return $this->lets($resource, $part->ability, null);
    }

    /**
     * The lenses that the user opens.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<Lens>
     */
    public function lenses(Resource $resource): array
    {
        return array_values(array_filter($resource->resolveLenses(), fn (Lens $lens): bool => $lens->ability === null || $this->allows($resource->through($lens), 'viewAny')));
    }

    /**
     * @param  Resource<*>  $resource
     * @param  list<Field>  $fields  Those that the user sees.
     * @param  (Closure(list<Item|class-string<FormAction<*, *>>>): list<Schema|SectionAction>)|null  $actions
     */
    public function form(Resource $resource, array $fields, ?Model $record, ?Closure $actions = null, bool $isLocked = false, ?string $lockReason = null): ShownForm
    {
        return new ShownForm($fields, fn (string $ability): bool => $this->lets($resource, $ability, $record), $actions, $isLocked, $lockReason);
    }

    /**
     * @param  Resource<*>  $resource
     * @param  Closure(list<Item|class-string<Action<*, *>>>): list<EntryAction>  $actions
     */
    public function infolist(Resource $resource, ?Model $record, Closure $actions, bool $leavesOutLazy = false): ShownInfolist
    {
        return new ShownInfolist($record, fn (string $ability): bool => $this->lets($resource, $ability, $record), $actions, $leavesOutLazy);
    }

    /**
     * Refuses a save of a record that the resource locks.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function refuseLocked(Resource $resource, Model $record): void
    {
        $reason = $resource->formLocked($record);
        if ($reason !== null) {
            throw new ConflictHttpException($reason);
        }
    }

    /**
     * Whether the user may change a field that they see.
     *
     * @param  Resource<*>  $resource
     */
    public function edits(Resource $resource, Field $field, ?Model $record): bool
    {
        return array_all($field->abilitiesToEdit(), fn (string $ability): bool => $this->lets($resource, $ability, $record));
    }

    /** @param Resource<*> $resource */
    public function decidesByRecord(Resource $resource, Column $item): bool
    {
        return $item->ability !== null && $this->takesRecord($resource, $item->ability);
    }

    /**
     * Whether the user may change the field of a new record, or perhaps of one that the policy decides on.
     *
     * @param  Resource<*>  $resource
     */
    public function mayLetEdit(Resource $resource, Field $field): bool
    {
        return ! $this->isGuest() && array_all(
            [...$field->abilitiesToSee(), ...$field->abilitiesToEdit()],
            fn (string $ability): bool => $this->takesRecord($resource, $ability) || $this->lets($resource, $ability, null),
        );
    }

    /** @param Resource<*> $resource */
    private function lets(Resource $resource, ?string $ability, ?Model $record): bool
    {
        $record ??= $resource instanceof PageResource ? $resource->record() : null;

        return $ability === null || $this->isOpen || ($record !== null || ! $this->takesRecord($resource, $ability))
            && $this->answers->inspect($ability, self::subject($resource, $record))->allowed();
    }

    /** @param Resource<*> $resource */
    private function takesRecord(Resource $resource, string $ability): bool
    {
        $resource = $resource instanceof SourceResource ? $resource->page : $resource;

        return (new AbilityNames($this->gate))->of($ability, $resource instanceof PageResource ? $resource->abilityModel() ?? [] : $resource->model())->takesRecord ?? false;
    }

    /** Whether the user may see an item of the sidebar or of the user menu, or a render hook's component. */
    public function allowsItem(NavigationItem|MenuItem|HookComponent $item): bool
    {
        return $item->ability === null || $this->answers->inspect($item->ability, $item->abilityModel ?? [])->allowed();
    }

    /**
     * What the gate is asked about: the record, the model whose policy answers, or nothing for a gate's own ability.
     *
     * @param  Resource<*>  $resource
     * @return Model|class-string<Model>|array{}
     */
    private static function subject(Resource $resource, ?Model $record): Model|string|array
    {
        if ($resource instanceof SourceResource) {
            return $resource->page->abilityModel() ?? [];
        }

        return $record ?? ($resource instanceof PageResource ? $resource->record() ?? $resource->abilityModel() ?? [] : $resource->model());
    }

    /**
     * What the ability of a page's action is asked about: the page's record, where the action names its model.
     *
     * @param  Resource<*>  $resource
     * @param  class-string<Model>|null  $model
     * @return Model|class-string<Model>|array{}
     */
    private static function ofPage(Resource $resource, ?string $model): Model|string|array
    {
        $record = $resource instanceof PageResource ? $resource->record() : null;

        return $model !== null && $record instanceof $model ? $record : $model ?? [];
    }

    /** @return list<string> */
    private static function abilities(Field|Column $item): array
    {
        return $item instanceof Field ? $item->abilitiesToSee() : array_filter([$item->ability]);
    }

    /**
     * Refuses a create, or an update of the record, that the user may not send, and any of a record that is locked. A
     * relation manager takes what it offers.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function authorizeSave(Resource $resource, ?Model $record): void
    {
        $this->authorize($resource, $record === null ? 'create' : 'update', $record);
        abort_if($resource instanceof ManagedResource && ! $resource->offers($record === null ? CreateAction::class : EditAction::class, $record), 403);
        if ($record !== null) {
            $this->refuseLocked($resource, $record);
        }
    }

    /**
     * Whether the user may change what links the records to their owner, or the one that is given. The related resource's
     * form may keep them from the foreign key.
     */
    public function relinks(ManagedResource $resource, ?Model $record): bool
    {
        $key = $resource->foreignKey();
        $fields = array_filter($resource->related->resolveForm()->fields, fn (Field $field): bool => array_key_exists($field->name(), $key));

        return array_all($fields, fn (Field $field): bool => $record === null
            ? $this->mayLetEdit($resource, $field)
            : $this->shows($resource, $field, $record) && $this->edits($resource, $field, $record));
    }

    /**
     * Whether the user may read what the log holds of a record that they view, which its policy's `viewActivity()` decides,
     * where it has one.
     *
     * @param  Resource<*>  $resource
     */
    public function readsActivity(Resource $resource, Model $record): bool
    {
        return ! $this->isGuest() && $this->allows($resource, 'view', $record) && (! $this->hasMethod($resource->model(), 'viewActivity') || $this->allows($resource, 'viewActivity', $record));
    }

    /**
     * Whether the user may export the list's records, which its policy's `export()` decides after `viewAny()`, where it has one.
     *
     * @param  Resource<*>  $resource
     */
    public function exports(Resource $resource): Response
    {
        $answer = $this->inspect($resource, 'viewAny');

        return $answer->allowed() && $this->hasMethod($resource->model(), 'export') ? $this->inspect($resource, 'export') : $answer;
    }

    /**
     * The resource's export, once its policy lets the user run it. Null where it has none.
     *
     * @param  Resource<*>  $resource
     *
     * @throws AuthorizationException
     */
    public function exporter(Resource $resource): ?Exporter
    {
        $this->exports($resource)->authorize();

        return $resource->resolveExporter();
    }

    /**
     * Whether the user may import records. The policy's `import()` decides where it has one, and else `create()`, unless the
     * import only updates.
     *
     * @param  Resource<*>  $resource
     */
    public function imports(Resource $resource, ?Importer $importer): Response
    {
        $answer = $this->inspect($resource, 'viewAny');

        return match (true) {
            $answer->denied() => $answer,
            $this->hasMethod($resource->model(), 'import') => $this->inspect($resource, 'import'),
            $importer?->isUpdateOnly === true => $answer,
            default => $this->inspect($resource, 'create'),
        };
    }

    /**
     * The resource's import, once its policy lets the user run it. Null where it has none.
     *
     * @param  Resource<*>  $resource
     *
     * @throws AuthorizationException
     */
    public function importer(Resource $resource): ?Importer
    {
        $importer = $resource->resolveImporter();
        $this->imports($resource, $importer)->authorize();

        return $importer;
    }

    /**
     * Whether the action's policy lets the user run it, on the record where it runs on one.
     *
     * @param  Resource<*>  $resource
     */
    public function answers(Resource $resource, BoundAction $action, ?Model $record): Response
    {
        if ($this->isGuest()) {
            return Response::deny();
        }
        $shown = $action->definition;
        $answer = match (true) {
            $shown instanceof ExportAction, $shown instanceof ExportBulkAction => $this->exports($resource),
            $shown instanceof ImportAction => $this->imports($resource, $resource->resolveImporter()),
            $action->handler instanceof FormAction => $this->mayRun($resource, $action->handler->ability(), $record),
            $action->handler instanceof PageAction => $this->answers->inspect($action->handler->ability(), self::ofPage($resource, $action->handler->abilityModel())),
            $action->handler !== null => $this->answers->inspect($action->handler->ability(), self::subject($resource, $record)),
            $shown instanceof UrlAction => $shown->ability === null ? Response::allow() : $this->answers->inspect($shown->ability, $shown->abilityModel ?? self::subject($resource, $record)),
            $action->isBuiltin('replicate') => $this->replicates($resource, $record),
            $shown instanceof ImpersonateAction => app(Impersonation::class)->inspect(request(), Auth::user(), $record instanceof Authenticatable ? $record : null),
            // Each record of a link is asked about as it links.
            $shown instanceof LinkAction => Response::allow(),
            $action->isBuiltin('edit'), $action->isBuiltin('detach'), $action->isBuiltin('dissociate') => $this->inspect($resource, 'update', $record),
            $shown instanceof DeleteAction, $shown instanceof DeleteBulkAction, $shown instanceof RestoreAction, $shown instanceof RestoreBulkAction,
            $shown instanceof ForceDeleteAction, $shown instanceof ForceDeleteBulkAction => $this->removes($resource, $action->name, $record),
            default => $this->inspect($resource, $action->name, $record),
        };

        return $answer->allowed() && $resource instanceof ManagedResource ? $this->refuses($resource, $action, $record) ?? $answer : $answer;
    }

    /**
     * Refuses a delete, a restore or a delete for good that the user may not run on the record.
     *
     * @param  Resource<*>  $resource
     * @param  string  $action  The built-in one's name.
     */
    public function authorizeRemoval(Resource $resource, string $action, Model $record): void
    {
        $this->removes($resource, $action, $record)->authorize();
    }

    /** @param Resource<*> $resource */
    public function mayRestore(Resource $resource, Model $record): bool
    {
        return $this->removes($resource, 'restore', $record)->allowed();
    }

    /**
     * Whether a record that the user deletes is theirs to take back, so that a delete needs no confirmation.
     *
     * @param  Resource<*>  $resource
     */
    public function keepsDeleted(Resource $resource): bool
    {
        return $resource->model()::isSoftDeletable() && $this->hasMethod($resource->model(), 'restore');
    }

    /**
     * A record goes to the trash once, and only from there back or for good.
     *
     * @param  Resource<*>  $resource
     */
    private function removes(Resource $resource, string $action, ?Model $record): Response
    {
        if ($record === null || Trash::holds($record) === ($action === 'delete')) {
            return Response::deny();
        }

        return $this->inspect($resource, $action === 'force-delete' ? 'forceDelete' : $action, $record);
    }

    /** @param Resource<*> $resource */
    private function mayRun(Resource $resource, ?string $ability, ?Model $record): Response
    {
        return match (true) {
            $ability === null => Response::allow(),
            $record === null && $this->takesRecord($resource, $ability) => Response::deny(),
            default => $this->answers->inspect($ability, self::subject($resource, $record)),
        };
    }

    /** What a relation manager asks beside the action's own ability. Null where it refuses nothing. */
    private function refuses(ManagedResource $resource, BoundAction $action, ?Model $record): ?Response
    {
        if (($action->isBuiltin('associate') || $action->isBuiltin('dissociate')) && ! $this->relinks($resource, $record)) {
            return Response::deny();
        }
        $update = $action->handler !== null && $record !== null ? $this->inspect($resource, 'update', $record) : null;

        return $update?->denied() ? $update : null;
    }

    /**
     * Refuses an action that the user sees nowhere on the record, or sees disabled.
     *
     * @param  Resource<*>  $resource
     */
    public function authorizeAction(Resource $resource, BoundAction $action, ?Model $record): void
    {
        abort_if(! $action->isVisible($record) || $action->isDisabled($record), 403);
        $this->answers($resource, $action, $record)->authorize();
    }

    /**
     * Whether the user runs the action, or perhaps on a record that the policy decides on.
     *
     * @param  Resource<*>  $resource
     */
    public function mayRunAction(Resource $resource, BoundAction $action): bool
    {
        if ($action->handler === null) {
            $ability = $action->isBuiltin('edit') ? 'update' : Str::camel($action->name);

            return ! $this->hasMethod($resource->model(), $ability) || $this->takesRecord($resource, $ability) || $this->allows($resource, $ability);
        }

        return $this->takesRecord($resource, $action->handler->ability() ?? '') || $this->answers($resource, $action, null)->allowed();
    }

    /**
     * A copy reads the record and creates another, and the policy's `replicate` may refuse it where it has one.
     *
     * @param  Resource<*>  $resource
     */
    private function replicates(Resource $resource, ?Model $record): Response
    {
        $answer = $this->inspect($resource, 'view', $record);
        if ($answer->allowed()) {
            $answer = $this->inspect($resource, 'create');
        }

        return $answer->allowed() && $this->hasMethod($resource->model(), 'replicate') ? $this->inspect($resource, 'replicate', $record) : $answer;
    }

    /**
     * Whether the user posts in the discussion of a record that they read. The policy's `discuss()` decides, where it has one.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function discusses(Resource $resource, Model $record): bool
    {
        return ! $this->hasMethod($resource->model(), 'discuss') || $this->allows($resource, 'discuss', $record);
    }

    /**
     * Whether the user edits and deletes the others' messages: the policy's `moderateDiscussion()`, or the ability that a
     * page names. Nobody does without it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function moderates(Resource $resource, ?Model $record = null): bool
    {
        if ($resource instanceof PageResource) {
            $ability = $resource->page instanceof Page ? $resource->page->moderateDiscussionAbility() : null;

            return $ability !== null && $this->allows($resource, $ability);
        }

        return $record !== null && $this->hasMethod($resource->model(), 'moderateDiscussion') && $this->allows($resource, 'moderateDiscussion', $record);
    }

    /** @param class-string<Model> $model */
    private function hasMethod(string $model, string $ability): bool
    {
        $policy = $this->gate->getPolicyFor($model);

        return is_object($policy) && is_callable([$policy, $ability]);
    }
}
