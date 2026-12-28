<?php

declare(strict_types=1);

namespace Halogen\Support;

/** @internal */
trait WithoutIcons
{
    /** Leaves out the icons that the enum gives its cases. A later `icons()` adds some of its own. */
    public function withoutIcons(): static
    {
        $this->icons = [];

        return $this;
    }
}
