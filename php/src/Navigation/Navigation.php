<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Closure;
use Halogen\Schema\UserMenuPosition;
use Illuminate\Contracts\Auth\Authenticatable;

/**
 * What a panel's builder says of its sidebar and its user menu.
 *
 * @internal
 */
final readonly class Navigation
{
    /**
     * @param  list<NavigationGroup>  $groups
     * @param  list<NavigationItem>  $items
     * @param  list<list<MenuItem>>  $userMenu
     * @param  (Closure(NavigationBuilder, Authenticatable): NavigationBuilder)|null  $build
     */
    public function __construct(public array $groups = [], public array $items = [], public array $userMenu = [], public ?Closure $build = null, public ?UserMenuPosition $userMenuPosition = null) {}

    /** @return list<\Halogen\Action\Item|class-string<\Halogen\Action\PageAction<*>>> Those that the user menu runs. */
    public function menuActions(): array
    {
        return array_values(array_filter(array_map(fn (MenuItem $item): mixed => $item->action, array_merge([], ...$this->userMenu))));
    }
}
