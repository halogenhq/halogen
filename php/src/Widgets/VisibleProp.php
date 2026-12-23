<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use Inertia\OptionalProp;
use Inertia\Rescuable;

/**
 * Data that the browser asks for as the user scrolls to it.
 *
 * @internal
 */
final class VisibleProp extends OptionalProp implements Rescuable
{
    public function shouldRescue(): bool
    {
        return true;
    }
}
