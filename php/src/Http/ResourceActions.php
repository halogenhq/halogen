<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\Page;
use Halogen\Resource;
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

    /** @param \Halogen\Resource<*> $resource */
    public function onRecord(Resource $resource, string $name): BoundAction
    {
        return $this->first($name, ActionKind::Record, [fn (): BoundActions => $this->ofRows($resource), ...$this->recordPages($resource)]);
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
