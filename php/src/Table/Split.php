<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Schema\Absent;
use Halogen\Schema\ColumnLayoutSplit;
use Halogen\Schema\ContainerSize;

/** Its parts side by side. */
final class Split extends CardLayout
{
    private ?ContainerSize $size = null;

    /** Puts the parts one under the other while the card is narrower. */
    public function from(ContainerSize $size): self
    {
        $this->size = $size;

        return $this;
    }

    protected function holding(array $components): ColumnLayoutSplit
    {
        return new ColumnLayoutSplit($components, $this->size ?? Absent::Property);
    }
}
