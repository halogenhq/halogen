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
use Halogen\Form\RecordsSelect;
use Halogen\Http\ActionForm;
use Halogen\Http\ActionRunner;
use Halogen\Http\BulkOutcome;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\ManagerAccess;
use Halogen\Relations\RelationLinks;
use Halogen\Relations\RelationManagers;
use Halogen\Schema\RecordOutcome;
use Illuminate\Auth\Access\AuthorizationException;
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
    ) {}

    /** @return list<string> The names of the relations that the resource opens. */
    public function opened(Exposed $at): array
    {
        $names = [];
        foreach ($this->registered->of($at->resource) as $manager) {
            if (in_array($manager->manager::class, $at->access->relationManagers, true)) {
                $names[] = $manager->name;
            }
        }

        return $names;
    }

    /**
     * @param  list<string>  $keys
     * @param  array<string, mixed>  $input  What the join table holds beside the keys.
     *
     * @throws ValidationException Under `keys` and `input`.
     */
    public function link(ManagedResource $managed, array $keys, array $input): void
    {
        $link = $this->placed($managed, fn (BoundAction $action): bool => $action->definition instanceof LinkAction);
        $this->access->authorizeAction($managed, $link, null);
        Invalid::under('input', function () use ($managed, $link, $keys, $input): void {
            $names = array_map(fn (Field $field): string => $field->name(), $this->form->fields($managed, $link));
            ProgramRecords::refuseUnknown($input, array_values(array_diff($names, [RecordsSelect::NAME])), '');
            $this->links->link($managed, $link, $this->form->values($managed, $link, [...$input, RecordsSelect::NAME => $keys]));
        }, [RecordsSelect::NAME => 'keys']);
    }

    /**
     * @param  list<string>  $keys
     * @return list<RecordOutcome>
     */
    public function unlink(ManagedResource $managed, array $keys): array
    {
        $unlink = $this->placed($managed, fn (BoundAction $action): bool => $action->isBuiltin('detach') || $action->isBuiltin('dissociate'));
        if (count($keys) > $managed->resolveTable()->maxSelectableRecords) {
            throw ValidationException::withMessages(['keys' => "Name at most {$managed->resolveTable()->maxSelectableRecords} records."]);
        }
        $outcome = $this->runner->onSelection($managed, $unlink, $keys, new NoInput, []);

        // The titles are the related resource's, which may keep them from programs.
        return $outcome instanceof BulkOutcome ? ProgramActions::outcomes($outcome->toArray(), $keys, false) : throw new LogicException('The built-in action answers with its outcome.');
    }

    /** The related records of a record that the user may update, which its resource opens and the token writes. */
    public function bound(Exposed $at, string $key, string $relation): ManagedResource
    {
        abort_unless(in_array($relation, $this->opened($at), true), 404);
        $this->gate->open($at, ProgramOperation::Relate);
        $managed = $this->managers->open($this->resources->bind($at->resource), $key, $relation);
        // A manager's own page takes a user who may only view its owner.
        $this->gate->authorize($at, ProgramOperation::Relate, $managed->owner);

        return $managed;
    }

    /** @param Closure(BoundAction): bool $isWanted */
    private function placed(ManagedResource $managed, Closure $isWanted): BoundAction
    {
        $offered = [...$this->actions->ofHeader($managed, Page::Index)->all(), ...$this->actions->ofToolbar($managed)->all(), ...$this->actions->ofRows($managed)->all()];

        return array_find($offered, $isWanted) ?? throw new AuthorizationException;
    }
}
