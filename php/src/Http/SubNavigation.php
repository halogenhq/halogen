<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\Page;
use Halogen\Navigation\SubNavigationPage;
use Halogen\PanelResources;
use Halogen\RelationManager;
use Halogen\Relations\RegisteredManager;
use Halogen\Relations\RelationManagers;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Icon;
use Halogen\Schema\SubNavigationItem;
use Illuminate\Database\Eloquent\Model;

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
     * @param  Page|class-string<RelationManager<*, *>>  $active
     * @return list<SubNavigationItem>
     */
    public function of(Resource $resource, Model $record, Page|string $active): array
    {
        return array_values(array_filter(array_map(fn (SubNavigationPage $page): ?SubNavigationItem => match (true) {
            $page->manager !== null => $this->relation($resource, $this->managers->page($resource, $page->manager), $record, $active === $page->manager),
            ! $this->access->allows($resource, $page->page === Page::Edit ? 'update' : 'view', $record) => null,
            $page->page === Page::Edit => new SubNavigationItem(Catalog::current()->message('resources.pages.edit.breadcrumb'), $this->resources->url($resource, 'edit', $record), Icon::Pencil, isActive: $active === Page::Edit),
            default => new SubNavigationItem(Catalog::current()->message('resources.pages.view.breadcrumb'), $this->resources->url($resource, 'show', $record), Icon::Eye, isActive: $active === Page::View),
        }, $resource->recordSubNavigation())));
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
