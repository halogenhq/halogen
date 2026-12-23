<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Schema\NavigationBadge;

/** A resource or a page whose item in the sidebar has a badge, such as a count. */
interface HasNavigationBadge
{
    /** Read after the page shows, for a user who sees the item. Null shows none. */
    public function navigationBadge(): ?NavigationBadge;
}
