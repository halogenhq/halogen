<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\Page;
use Halogen\Navigation\SubNavigationPage;
use Halogen\PanelResources;
use Halogen\Resource;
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
    public function __construct(private PanelResources $resources, private ResourceAccess $access) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<SubNavigationItem>
     */
    public function of(Resource $resource, Model $record, Page $active): array
    {
        $isOpen = fn (SubNavigationPage $page): bool => $this->access->allows($resource, $page->page === Page::Edit ? 'update' : 'view', $record);

        return array_map(fn (SubNavigationPage $page): SubNavigationItem => $page->page === Page::Edit
            ? new SubNavigationItem(Catalog::current()->message('resources.pages.edit.breadcrumb'), $this->resources->url($resource, 'edit', $record), Icon::Pencil, isActive: $active === Page::Edit)
            : new SubNavigationItem(Catalog::current()->message('resources.pages.view.breadcrumb'), $this->resources->url($resource, 'show', $record), Icon::Eye, isActive: $active === Page::View),
            array_values(array_filter($resource->recordSubNavigation(), $isOpen)));
    }
}
