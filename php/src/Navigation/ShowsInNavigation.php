<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;

/** Where the sidebar shows an item. */
trait ShowsInNavigation
{
    public function navigationIcon(): Icon|CustomIcon|null
    {
        return null;
    }

    /** The label of the item's group, as the panel's `navigationGroups()` names it. */
    public function navigationGroup(): ?string
    {
        return null;
    }

    /** The items with a sort come first in their group, lowest first. */
    public function navigationSort(): ?int
    {
        return null;
    }
}
