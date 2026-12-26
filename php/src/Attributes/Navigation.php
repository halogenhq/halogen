<?php

declare(strict_types=1);

namespace Halogen\Attributes;

use Attribute;
use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use UnitEnum;

/**
 * Where the sidebar shows a resource, a page or a cluster, when it is the same for everyone. A method of the same name,
 * such as `navigationIcon()`, wins over it.
 */
#[Attribute(Attribute::TARGET_CLASS)]
final readonly class Navigation
{
    /**
     * @param  UnitEnum|string|null  $group  As the panel's `navigationGroups()` names it.
     * @param  int|null  $sort  The items with a sort come first in their group, lowest first.
     */
    public function __construct(public Icon|CustomIcon|null $icon = null, public UnitEnum|string|null $group = null, public ?int $sort = null) {}
}
