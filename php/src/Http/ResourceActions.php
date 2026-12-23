<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\ClientAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\Item;
use Halogen\Action\Page;
use Halogen\Action\RestoreAction;
use Halogen\Action\SaveSectionAction;
use Halogen\Action\UrlAction;
use Halogen\Form\Field;
use Halogen\Form\Layout;
use Halogen\Form\ShownForm;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Lens;
use Illuminate\Contracts\Container\Container;

/**
 * The actions that a resource places on its table and in its pages' headers.
 *
 * @internal
 */
final readonly class ResourceActions
{
    public function __construct(private Container $container) {}

    /** @param \Halogen\Resource<*> $resource */
    public function ofRows(Resource $resource): BoundActions
    {
        return BoundActions::of($resource->resolveTable()->recordActions, $resource->model(), $this->container);
    }

    /** @param \Halogen\Resource<*> $resource */
    public function ofToolbar(Resource $resource): BoundActions
    {
        return BoundActions::of($resource->resolveTable()->toolbarActions, $resource->model(), $this->container);
    }

    /** @param \Halogen\Resource<*> $resource */
    public function ofHeader(Resource $resource, Page $page): BoundActions
    {
        return BoundActions::of($resource->resolveHeaderActions($page), $resource->model(), $this->container, isOfRecords: $page === Page::View || $page === Page::Edit);
    }

    /**
     * Those of a form that the server runs.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<Item|class-string<HasDefinition<*, *>>>  $items
     */
    public function inLayout(Resource $resource, array $items): BoundActions
    {
        return BoundActions::of(array_values(array_filter($items, fn (Item|string $item): bool => ! $item instanceof SaveSectionAction && ! $item instanceof ClientAction)), $resource->model(), $this->container, isOfRecords: false);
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
        $placed = [...$this->ofRows($resource)->all(), ...$this->ofHeader($resource, Page::View)->all()];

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
        $restore = $name === 'restore' && $resource->hasTrash() ? [fn (): BoundActions => BoundActions::of([RestoreAction::make()], $resource->model(), $this->container)] : [];

        return $this->first($name, ActionKind::Record, [fn (): BoundActions => $this->ofRows($resource), ...$this->recordPages($resource), ...$this->lenses($resource, $this->ofRows(...)), ...$restore]);
    }

    /** @param \Halogen\Resource<*> $resource */
    public function onSelection(Resource $resource, string $name): BoundAction
    {
        return $this->first($name, ActionKind::Bulk, [fn (): BoundActions => $this->ofToolbar($resource)]);
    }

    /** @param \Halogen\Resource<*> $resource */
    public function onResource(Resource $resource, string $name): BoundAction
    {
        return $this->first($name, ActionKind::Resource, [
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
     * @param  \Halogen\Resource<*>  $resource
     * @return list<Closure(): BoundActions>
     */
    private function recordPages(Resource $resource): array
    {
        return [
            ...($resource->isSimple() ? [] : [fn (): BoundActions => $this->ofHeader($resource, Page::Edit)]),
            fn (): BoundActions => $this->ofHeader($resource, Page::View),
        ];
    }

    /** @param list<Closure(): BoundActions> $places */
    private function first(string $name, ActionKind $kind, array $places): BoundAction
    {
        foreach ($places as $place) {
            $action = $place()->find($name);
            if ($action?->kind === $kind) {
                return $action;
            }
        }
        abort(404);
    }
}
