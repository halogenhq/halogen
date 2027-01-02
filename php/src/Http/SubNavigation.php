<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\Page;
use Halogen\Eloquent\Trash;
use Halogen\HasNavigationBadge;
use Halogen\Navigation\SubNavigationPage;
use Halogen\PanelResources;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Icon;
use Halogen\Schema\Map;
use Halogen\Schema\SubNavigationItem;
use Illuminate\Database\Eloquent\Model;
use Inertia\DeferProp;
use Inertia\Inertia;

/**
 * The pages of a record that the user may open.
 *
 * @internal
 */
final readonly class SubNavigation
{
    public function __construct(private PanelResources $resources, private RelationManagers $managers, private ResourceAccess $access) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Page|class-string  $active  The page that is open: the manager's or the nested resource's class, for one of theirs.
     * @return array{subNavigation: list<SubNavigationItem>, subNavigationBadges?: DeferProp}
     */
    public function props(Resource $resource, Model $record, Page|string $active): array
    {
        $badged = array_filter($this->nested($resource, $record), fn (Resource $nested): bool => $nested instanceof HasNavigationBadge);

        return [
            'subNavigation' => $this->of($resource, $record, $active),
            ...($badged === [] ? [] : ['subNavigationBadges' => Inertia::defer(function () use ($badged): Map {
                $badges = [];
                foreach ($badged as $nested) {
                    $badges[$this->resources->url($nested, 'index')] = rescue($nested->navigationBadge(...));
                }

                return new Map(array_filter($badges));
            })]),
        ];
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Page|class-string  $active
     * @return list<SubNavigationItem>
     */
    private function of(Resource $resource, Model $record, Page|string $active): array
    {
        $nested = $this->nested($resource, $record);

        return array_values(array_filter(array_map(fn (SubNavigationPage $page): ?SubNavigationItem => match (true) {
            $page->own !== null => $this->page($resource, $page->own, $record, $active === $page->own),
            $page->nested !== null => isset($nested[$page->nested]) ? $this->list($nested[$page->nested], $active === $page->nested) : null,
            $page->manager !== null => $this->relation($resource, $this->managers->page($resource, $page->manager), $record, $active === $page->manager),
            ! $this->access->opens($resource, $page->page ?? Page::View, $record) => null,
            $page->page === Page::Edit => new SubNavigationItem(Catalog::current()->message('resources.pages.edit.breadcrumb'), $this->resources->url($resource, 'edit', $record), Icon::Pencil, isActive: $active === Page::Edit),
            default => new SubNavigationItem(Catalog::current()->message('resources.pages.view.breadcrumb'), $this->resources->url($resource, 'show', $record), Icon::Eye, isActive: $active === Page::View),
        }, $resource->recordSubNavigation())));
    }

    /**
     * The nested resources of the record that the user may open. One in the trash opens none.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return array<class-string, \Halogen\Resource<Model>>
     */
    private function nested(Resource $resource, Model $record): array
    {
        $nested = [];
        foreach ($resource->recordSubNavigation() as $page) {
            if ($page->nested === null || Trash::holds($record)) {
                continue;
            }
            $under = $this->resources->get($page->nested)->under($record);
            if ($this->access->allows($resource, 'view', $record) && $this->access->allows($under, 'viewAny')) {
                $nested[$page->nested] = $under;
            }
        }

        return $nested;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  class-string  $class
     */
    private function page(Resource $resource, string $class, Model $record, bool $isActive): ?SubNavigationItem
    {
        if (Trash::holds($record)) {
            return null;
        }
        $page = $this->resources->get(PageResource::nameOf($resource::class, $class))->inside($resource)->under($record);

        return $page instanceof PageResource && $this->access->allows($page, 'viewAny')
            ? new SubNavigationItem($page->page->title(), $this->resources->url($page, 'index'), $page->page->navigationIcon() ?? Absent::Property, isActive: $isActive)
            : null;
    }

    /** @param \Halogen\Resource<Model> $nested */
    private function list(Resource $nested, bool $isActive): SubNavigationItem
    {
        return new SubNavigationItem($nested->navigationLabel(), $this->resources->url($nested, 'index'), $nested->navigationIcon() ?? Absent::Property, isActive: $isActive);
    }

    /** @param \Halogen\Resource<Model> $resource */
    private function relation(Resource $resource, RegisteredManager $registered, Model $record, bool $isActive): ?SubNavigationItem
    {
        $related = $this->resources->ofModel($registered->related());
        $isOpen = $related !== null && $this->access->allows($resource, 'view', $record) && $this->access->allows($related, 'viewAny') && $registered->manager->isVisible($record);

        return $isOpen ? new SubNavigationItem(
            $registered->manager->shownTitle($registered->owner),
            $this->resources->url($resource, "relation.{$registered->slug()}", $record),
            $registered->manager->icon() ?? Absent::Property,
            isActive: $isActive,
        ) : null;
    }
}
