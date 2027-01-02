<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\ActionGroup;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\ClientAction;
use Halogen\Action\ExportAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\ImportAction;
use Halogen\Action\Input;
use Halogen\Action\Item;
use Halogen\Action\Page;
use Halogen\Action\RestoreAction;
use Halogen\Action\SaveSectionAction;
use Halogen\Action\TransferAction;
use Halogen\Action\UrlAction;
use Halogen\Form\Field;
use Halogen\Form\Layout;
use Halogen\Form\ShownForm;
use Halogen\Http\Pages\OfRecord;
use Halogen\Navigation\SubNavigationPage;
use Halogen\Page as PanelPage;
use Halogen\RecordPage;
use Halogen\Relations\ManagedResource;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Lens;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * The actions that a resource places on its table and in its pages' headers.
 *
 * @internal
 */
#[Scoped]
final readonly class ResourceActions
{
    public function __construct(private Container $container, private ResourceAccess $access) {}

    /** @param \Halogen\Resource<*> $resource */
    public function ofRows(Resource $resource): BoundActions
    {
        return BoundActions::of($this->access->table($resource)->recordActions, $resource->model(), $this->container);
    }

    /** @param \Halogen\Resource<*> $resource */
    public function ofToolbar(Resource $resource): BoundActions
    {
        return BoundActions::of($this->access->table($resource)->toolbarActions, $resource->model(), $this->container);
    }

    /** @param \Halogen\Resource<*> $resource */
    public function ofHeader(Resource $resource, Page $page): BoundActions
    {
        $holder = $resource->parentResource();
        if ($resource instanceof PageResource && $resource->page instanceof OfRecord && $holder !== null) {
            return $this->ofRecordPage($holder, $resource->page->declared());
        }
        $actions = $resource->resolveHeaderActions($page);

        return BoundActions::of($page === Page::Index ? [...$actions, ...self::transfers($resource, $actions)] : $actions, $resource->model(), $this->container, isOfRecords: $page === Page::View || $page === Page::Edit);
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  RecordPage<*, *>  $page
     */
    private function ofRecordPage(Resource $resource, RecordPage $page): BoundActions
    {
        return BoundActions::of($page->headerActions(), $resource->model(), $this->container);
    }

    /** Those over a manager's table that run on its owner. */
    public function ofOwner(ManagedResource $resource): BoundActions
    {
        return BoundActions::of($resource->registered->ownerActions(), $resource->holder->model(), $this->container);
    }

    /**
     * Those of a form that the server runs.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<Item|class-string<HasDefinition<*, *>>>  $items
     */
    public function inLayout(Resource $resource, array $items): BoundActions
    {
        return BoundActions::of(array_values(array_filter($items, fn (Item|string $item): bool => ! $item instanceof SaveSectionAction && ! $item instanceof ClientAction)), self::formModel($resource), $this->container, isOfRecords: false);
    }

    /**
     * What a form of the resource holds: a record of its model, or the data of the page that it stands for.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return class-string<Model|Input>
     */
    public static function formModel(Resource $resource): string
    {
        return $resource instanceof PageResource && $resource->page instanceof PanelPage ? $resource->page->data() : $resource->model();
    }

    /**
     * Those that the user sees in the form of the page.
     *
     * @param  \Halogen\Resource<*>  $resource
     */
    public function ofForm(Resource $resource, ShownForm $form, Operation $operation): BoundActions
    {
        $layouts = array_filter($resource->resolveForm()->layouts(), fn (Layout $layout): bool => $layout->isSeen($form) && ! in_array($operation, $layout->shown->hiddenOn, true));

        $fields = array_filter($form->fields(), fn (Field $field): bool => $field->showsOn($operation));

        return $this->inLayout($resource, array_merge([], ...array_map(fn (Layout|Field $part): array => $part->actions(), [...array_values($fields), ...array_values($layouts)])));
    }

    /**
     * The action as the rows or the View page's header place it, which an infolist shows too. Null where neither does.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  Item|class-string<HasDefinition<*, *>>  $item
     */
    public function placed(Resource $resource, Item|string $item): ?BoundAction
    {
        $named = BoundActions::of([$item], $resource->model(), $this->container)->all()[0] ?? null;
        if ($named === null || $named->definition instanceof UrlAction) {
            return $named;
        }
        $placed = [...$this->ofRows($resource)->all(), ...($resource->hasViewPage() ? $this->ofHeader($resource, Page::View)->all() : [])];

        return array_find($placed, fn (BoundAction $action): bool => $action->isOnRecords()
            && ($action->handler === null ? $action->name === $named->name : $named->handler !== null && $action->handler::class === $named->handler::class));
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  class-string  $class
     */
    public function placedOnRecord(Resource $resource, string $class): ?BoundAction
    {
        $placed = array_merge($this->ofRows($resource)->all(), ...array_map(fn (Closure $page): array => $page()->all(), $this->recordPages($resource)));

        return array_find($placed, fn (BoundAction $action): bool => $action->kind === ActionKind::Record && $action->handler instanceof $class);
    }

    /** @param \Halogen\Resource<*> $resource */
    public function onRecord(Resource $resource, string $name): BoundAction
    {
        // The toast of a delete offers it, wherever the resource places it.
        $restore = $name === 'restore' && $resource->hasTrash() && ! ($resource instanceof ManagedResource && $resource->isReadOnly) ? [fn (): BoundActions => BoundActions::of([RestoreAction::make()], $resource->model(), $this->container)] : [];

        return $this->first($resource, $name, ActionKind::Record, [fn (): BoundActions => $this->ofRows($resource), ...$this->recordPages($resource), ...$this->lenses($resource, $this->ofRows(...)), ...$restore]);
    }

    /**
     * The name of the action that a button outside the resource's pages runs, which has no place for a form and names no version.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  class-string<Action<*, *>>  $class
     */
    public function runnable(Resource $resource, string $class): string
    {
        foreach ([fn (): BoundActions => $this->ofRows($resource), ...$this->recordPages($resource)] as $place) {
            $action = array_find($place()->all(), fn (BoundAction $action): bool => $action->handler !== null && $class === $action->handler::class);
            if ($action === null) {
                continue;
            }
            if ($action->fields !== []) {
                throw new LogicException("A button of a notification can't run {$class}, whose form it has no place for. Link to the record's page.");
            }
            if ($action->isVersioned()) {
                throw new LogicException("A button of a notification can't run {$class}, which requires the version of the record. Link to the record's page.");
            }

            return $action->name;
        }
        throw new LogicException($resource::class." has no record action {$class} to run.");
    }

    /**
     * The action of the class as the resource places it, for a program that the resource opens it to.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  class-string  $class
     */
    public function opened(Resource $resource, string $class): ?BoundAction
    {
        foreach ($this->all($resource) as $action) {
            if (($action->handler ?? $action->definition)::class === $class) {
                return $action;
            }
        }

        return null;
    }

    /**
     * Those of every place, as each has them.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return iterable<BoundAction>
     */
    public function all(Resource $resource): iterable
    {
        $places = [
            fn (): BoundActions => $this->ofRows($resource),
            fn (): BoundActions => $this->ofToolbar($resource),
            fn (): BoundActions => $this->ofHeader($resource, Page::Index),
            fn (): BoundActions => $this->ofHeader($resource, Page::Create),
            ...$this->recordPages($resource),
            ...$this->lenses($resource, $this->ofRows(...)),
            ...$this->lenses($resource, $this->ofToolbar(...)),
        ];
        foreach ($places as $place) {
            foreach ($place()->all() as $action) {
                yield $action;
            }
        }
    }

    /**
     * Whether a row or a page of a record has the action.
     *
     * @param  \Halogen\Resource<*>  $resource
     */
    public function has(Resource $resource, string $name): bool
    {
        return array_any([fn (): BoundActions => $this->ofRows($resource), ...$this->recordPages($resource), ...$this->lenses($resource, $this->ofRows(...))],
            fn (Closure $place): bool => array_any($place()->all(), fn (BoundAction $action): bool => $action->name === $name));
    }

    /** @param \Halogen\Resource<*> $resource */
    public function onSelection(Resource $resource, string $name): BoundAction
    {
        return $this->first($resource, $name, ActionKind::Bulk, [fn (): BoundActions => $this->ofToolbar($resource)]);
    }

    /** @param \Halogen\Resource<*> $resource */
    public function onResource(Resource $resource, string $name): BoundAction
    {
        return $this->first($resource, $name, ActionKind::Resource, [
            fn (): BoundActions => $this->ofHeader($resource, Page::Index),
            fn (): BoundActions => $this->ofHeader($resource, Page::Create),
            fn (): BoundActions => $this->ofToolbar($resource),
            ...$this->recordPages($resource),
            ...$this->lenses($resource, $this->ofToolbar(...)),
        ]);
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  Closure(\Halogen\Resource<*>): BoundActions  $of
     * @return list<Closure(): BoundActions>
     */
    private function lenses(Resource $resource, Closure $of): array
    {
        return array_map(fn (Lens $lens): Closure => fn (): BoundActions => $of($resource->through($lens)), $resource->resolveLenses());
    }

    /**
     * The headers of the pages that a record has, and of the managers on them.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @return list<Closure(): BoundActions>
     */
    public function recordPages(Resource $resource): array
    {
        $own = array_filter(array_map(fn (SubNavigationPage $page): ?string => $page->own, $resource->recordSubNavigation()));

        return [
            ...($resource->isSimple() || ! $resource->hasEditPage() ? [] : [fn (): BoundActions => $this->ofHeader($resource, Page::Edit)]),
            ...($resource->hasViewPage() ? [fn (): BoundActions => $this->ofHeader($resource, Page::View)] : []),
            ...array_map(fn (string $class): Closure => function () use ($resource, $class): BoundActions {
                /** @var RecordPage<Model, Input> $page */
                $page = $this->container->make($class);

                return $this->ofRecordPage($resource, $page);
            }, array_values($own)),
            fn (): BoundActions => BoundActions::of(
                array_merge([], ...array_map(fn (RegisteredManager $one): array => $one->ownerActions(), $this->container->make(RelationManagers::class)->of($resource))),
                $resource->model(),
                $this->container,
            ),
        ];
    }

    /**
     * Whether a page offers the user the export or the import: a read-only table offers none, and a page's header may.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  class-string<TransferAction>  $transfer
     */
    public function offers(Resource $resource, string $transfer): bool
    {
        if (! $this->access->isReadOnly($resource)) {
            return true;
        }
        $headers = [fn (): BoundActions => $this->ofHeader($resource, Page::Index), fn (): BoundActions => $this->ofHeader($resource, Page::Create), ...$this->recordPages($resource)];

        return array_any($headers, fn (Closure $header): bool => array_any($header()->all(), fn (BoundAction $action): bool => $action->definition instanceof $transfer));
    }

    /**
     * The resource's import and export, for one that nothing else over the list places.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<Item|class-string<HasDefinition<*, *>>>  $header
     * @return list<TransferAction>
     */
    private static function transfers(Resource $resource, array $header): array
    {
        $placed = array_map(fn (TransferAction $action): string => $action->builtin(), ActionGroup::within([...$header, ...$resource->resolveTable()->toolbarActions], TransferAction::class));
        $transfers = array_filter([$resource->resolveImporter() === null ? null : ImportAction::make(), $resource->resolveExporter() === null ? null : ExportAction::make()]);

        return array_values(array_filter($transfers, fn (TransferAction $action): bool => ! in_array($action->builtin(), $placed, true)));
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<Closure(): BoundActions>  $places
     *
     * @throws AuthorizationException
     */
    private function first(Resource $resource, string $name, ActionKind $kind, array $places): BoundAction
    {
        // An export and an import run from their dialogs.
        $isAsked = fn (?BoundAction $action): bool => $action?->kind === $kind && ! $action->definition instanceof TransferAction;
        foreach ($places as $place) {
            $action = $place()->find($name);
            if ($action !== null && $isAsked($action)) {
                return $action;
            }
        }
        $table = $resource->resolveTable();
        if ($this->access->isReadOnly($resource) && array_any([$table->recordActions, $table->toolbarActions], fn (array $offered): bool => $isAsked(BoundActions::of($offered, $resource->model(), $this->container)->find($name)))) {
            throw new AuthorizationException;
        }
        abort(404);
    }
}
