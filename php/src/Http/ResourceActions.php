<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\Action;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\HasDefinition;
use Halogen\Action\Item;
use Halogen\Action\Page;
use Halogen\Action\SaveSectionAction;
use Halogen\Form\Layout;
use Halogen\Form\ShownForm;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * The actions that a resource places on its table and in its pages' headers.
 *
 * @internal
 */
final readonly class ResourceActions
{
    public function __construct(private Container $container, private PanelResources $resources) {}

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
     * Those of a layout.
     *
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<Item|class-string<HasDefinition<*, *>>>  $items
     */
    public function inLayout(Resource $resource, array $items): BoundActions
    {
        return BoundActions::of(array_values(array_filter($items, fn (Item|string $item): bool => ! $item instanceof SaveSectionAction)), $resource->model(), $this->container, isOfRecords: false);
    }

    /**
     * Those that the user sees in the form of the page.
     *
     * @param  \Halogen\Resource<*>  $resource
     */
    public function ofForm(Resource $resource, ShownForm $form, Operation $operation): BoundActions
    {
        $layouts = array_filter($resource->resolveForm()->layouts(), fn (Layout $layout): bool => $layout->isSeen($form) && ! in_array($operation, $layout->shown->hiddenOn, true));

        return $this->inLayout($resource, array_merge([], ...array_map(fn (Layout $layout): array => $layout->actions(), array_values($layouts))));
    }

    /** @param \Halogen\Resource<*> $resource */
    public function onRecord(Resource $resource, string $name): BoundAction
    {
        return $this->first($name, ActionKind::Record, [fn (): BoundActions => $this->ofRows($resource), ...$this->recordPages($resource)]);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  class-string<Action<*, *>>  $class
     */
    public function runUrl(Resource $resource, Model $record, string $class): string
    {
        foreach ([fn (): BoundActions => $this->ofRows($resource), ...$this->recordPages($resource)] as $place) {
            $action = array_find($place()->all(), fn (BoundAction $action): bool => $action->handler !== null && $class === $action->handler::class);
            if ($action === null) {
                continue;
            }
            if ($action->fields !== []) {
                throw new LogicException("A button of a notification can't run {$class}, whose form it has no place for. Link to the record's page.");
            }

            return $this->resources->url($resource, 'record-action', $record).'/'.$action->name;
        }
        throw new LogicException($resource::class." has no record action {$class} to run.");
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
        ]);
    }

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @return list<Closure(): BoundActions>
     */
    private function recordPages(Resource $resource): array
    {
        return $resource->isSimple() ? [] : [
            fn (): BoundActions => $this->ofHeader($resource, Page::Edit),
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
