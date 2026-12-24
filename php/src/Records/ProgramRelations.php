<?php

declare(strict_types=1);

namespace Halogen\Records;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Action\LinkAction;
use Halogen\Action\NoInput;
use Halogen\Action\Page;
use Halogen\Ai\ProgramOperation;
use Halogen\Form\Field;
use Halogen\Form\Form;
use Halogen\Form\RecordsSelect;
use Halogen\Http\ActionForm;
use Halogen\Http\ActionRunner;
use Halogen\Http\BulkOutcome;
use Halogen\Http\FormAccess;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\ManagerAccess;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationLinks;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Schema\RecordOutcome;
use Halogen\Tenancy\Subscription;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\ValidationException;
use LogicException;

/**
 * Links related records to a record for a program, and unlinks them, as the relation manager of its page does.
 *
 * @internal
 */
final readonly class ProgramRelations
{
    public function __construct(
        private PanelResources $resources,
        private ProgramGate $gate,
        private RelationManagers $registered,
        private ManagerAccess $managers,
        private ResourceAccess $access,
        private ResourceActions $actions,
        private ActionForm $form,
        private ActionRunner $runner,
        private RelationLinks $links,
        private FormAccess $fields,
        private Subscription $subscription,
    ) {}

    /** @return list<string> The names of the relations that the resource opens. */
    public function opened(Exposed $at): array
    {
        return array_map(fn (RegisteredManager $manager): string => $manager->name, $this->managers($at));
    }

    /** @return list<RegisteredManager> */
    public function managers(Exposed $at): array
    {
        return array_values(array_filter($this->registered->of($at->resource), fn (RegisteredManager $manager): bool => in_array($manager->manager::class, $at->access->relationManagers, true)));
    }

    /** @return \Halogen\Resource<Model> */
    public function relatedBy(Exposed $at, string $relation): Resource
    {
        $manager = array_find($this->managers($at), fn (RegisteredManager $manager): bool => $manager->name === $relation);

        return ($manager === null ? null : $this->resources->ofModel($manager->related())) ?? abort(404);
    }

    /**
     * The actions that link related records to one, and unlink them, which a user of the manager's page has.
     *
     * @return array<string, BoundAction> By name.
     */
    public function actions(ManagedResource $managed): array
    {
        $links = [];
        foreach ($this->placed($managed) as $action) {
            if (self::links($action) || self::unlinks($action)) {
                $links[$action->name] ??= $action;
            }
        }

        return $links;
    }

    /** What the relation's description needs, on no record. */
    public function unbound(Exposed $at, RegisteredManager $manager): ManagedResource
    {
        return $this->registered->bind($at->resource, $manager, new ($at->resource->model()), 'update');
    }

    /**
     * @param  list<string>  $keys
     * @param  array<string, mixed>  $input  What the join table holds beside the keys.
     *
     * @throws ValidationException Under `keys` and `input`.
     */
    public function link(ManagedResource $managed, array $keys, array $input): void
    {
        [$link, $values] = $this->linking($managed, $keys, $input);
        Invalid::under('input', fn () => $this->links->link($managed, $link, $values), [RecordsSelect::NAME => 'keys']);
    }

    /**
     * Asks all that a link does, and links nothing.
     *
     * @param  list<string>  $keys
     * @param  array<string, mixed>  $input
     *
     * @throws ValidationException Under `keys` and `input`.
     */
    public function checkLink(ManagedResource $managed, array $keys, array $input): void
    {
        $this->linking($managed, $keys, $input);
    }

    /**
     * @param  list<string>  $keys
     * @param  array<string, mixed>  $input
     * @return array{BoundAction, array<string, mixed>}
     */
    private function linking(ManagedResource $managed, array $keys, array $input): array
    {
        self::checkCount($managed, $keys);
        $link = $this->first($managed, self::links(...));
        $this->access->authorizeAction($managed, $link, null);

        return [$link, Invalid::under('input', function () use ($managed, $link, $keys, $input): array {
            $names = array_map(fn (Field $field): string => $field->name(), $this->form->fields($managed, $link));
            ProgramRecords::refuseUnknown($input, array_values(array_diff($names, [RecordsSelect::NAME])), '');

            return $this->form->values($managed, $link, [...$input, RecordsSelect::NAME => $keys]);
        }, [RecordsSelect::NAME => 'keys'])];
    }

    /**
     * @param  list<string>  $keys
     * @return list<RecordOutcome>
     */
    public function unlink(ManagedResource $managed, array $keys): array
    {
        $unlink = $this->first($managed, self::unlinks(...));
        self::checkCount($managed, $keys);
        $outcome = $this->runner->onSelection($managed, $unlink, $keys, new NoInput, []);

        // The titles are the related resource's, which may keep them from programs.
        return $outcome instanceof BulkOutcome ? ProgramActions::outcomes($outcome->toArray(), $keys, false) : throw new LogicException('The built-in action answers with its outcome.');
    }

    /**
     * @param  list<string>  $keys
     *
     * @throws ValidationException
     */
    public static function checkCount(ManagedResource $managed, array $keys): void
    {
        $most = $managed->resolveTable()->maxSelectableRecords;
        if (count($keys) > $most) {
            throw ValidationException::withMessages(['keys' => "Name at most {$most} records."]);
        }
    }

    /** The related records of a record that the user may update, which its resource opens and the token writes. */
    public function bound(Exposed $at, string $key, string $relation): ManagedResource
    {
        abort_unless(in_array($relation, $this->opened($at), true), 404);
        $this->gate->open($at, ProgramOperation::Relate);
        $this->subscription->authorize($this->relatedBy($at, $relation));
        $managed = $this->managers->open($this->resources->bind($at->resource), $key, $relation);
        // A manager's own page takes a user who may only view its owner.
        $this->gate->authorize($at, ProgramOperation::Relate, $managed->owner);

        return $managed;
    }

    /** @return list<Field> What the join table holds beside the keys, as the user sees it. */
    public function rowFields(ManagedResource $managed, Form $row): array
    {
        return $this->fields->seen($managed, $row->fields, null);
    }

    public static function links(BoundAction $action): bool
    {
        return $action->definition instanceof LinkAction;
    }

    public static function unlinks(BoundAction $action): bool
    {
        return $action->isBuiltin('detach') || $action->isBuiltin('dissociate');
    }

    /** @param Closure(BoundAction): bool $isWanted */
    private function first(ManagedResource $managed, Closure $isWanted): BoundAction
    {
        return array_find($this->placed($managed), $isWanted) ?? throw new AuthorizationException;
    }

    /** @return list<BoundAction> */
    private function placed(ManagedResource $managed): array
    {
        return [...$this->actions->ofHeader($managed, Page::Index)->all(), ...$this->actions->ofToolbar($managed)->all(), ...$this->actions->ofRows($managed)->all()];
    }
}
