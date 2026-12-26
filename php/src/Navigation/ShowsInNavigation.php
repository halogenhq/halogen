<?php

declare(strict_types=1);

namespace Halogen\Navigation;

use Halogen\Attributes\ClassAttributes;
use Halogen\Attributes\Navigation as Attribute;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use UnitEnum;

/** Where the sidebar shows an item. `#[Navigation]` says it for everyone, and a method for the current user or request. */
trait ShowsInNavigation
{
    public function navigationIcon(): Icon|CustomIcon|null
    {
        return ClassAttributes::of($this, Attribute::class)?->icon;
    }

    /** The item's group, as the panel's `navigationGroups()` names it. */
    public function navigationGroup(): UnitEnum|string|null
    {
        return ClassAttributes::of($this, Attribute::class)?->group;
    }

    /** The items with a sort come first in their group, lowest first. */
    public function navigationSort(): ?int
    {
        return ClassAttributes::of($this, Attribute::class)?->sort;
    }
}
