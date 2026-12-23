<?php

declare(strict_types=1);

namespace Halogen\Screens;

use Halogen\Assistant\AssistantAccess;
use Halogen\Http\Catalog;
use Halogen\Icons\IconDrawings;
use Halogen\PanelResources;
use Halogen\Schema\Absent;
use Halogen\Schema\Icon;
use Halogen\Schema\NavigationGroup;
use Halogen\Schema\NavigationItem;
use Illuminate\Http\Request;

/**
 * The saved screens in the sidebar, after the panel's own groups, with the pinned ones under them.
 *
 * @internal
 */
final readonly class ScreensNavigation
{
    public function __construct(private AssistantAccess $access, private SavedScreens $screens, private PanelResources $resources) {}

    /** @return list<NavigationGroup> */
    public function groups(Request $request): array
    {
        if (! $this->access->opensScreens($request)) {
            return [];
        }
        $catalog = Catalog::current();
        $url = $this->resources->route('screens.index');
        $pinned = array_map(function (StoredScreen $screen): NavigationItem {
            $url = $this->resources->route('screens.show', ['screen' => $screen->id]);

            return new NavigationItem("{$url}*", $screen->title, $url);
        }, $this->screens->pinned());
        $items = [new NavigationItem("{$url}*", $catalog->message('screens.title'), $url, children: $pinned ?: Absent::Property, icon: Icon::LayoutDashboard)];

        return [new NavigationGroup($items, iconNodes: IconDrawings::in($items) ?? Absent::Property, label: $catalog->message('assistant.title'))];
    }
}
