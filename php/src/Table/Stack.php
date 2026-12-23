<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Schema\Absent;
use Halogen\Schema\Alignment;
use Halogen\Schema\ColumnLayoutStack;

/** Its parts one under the other. */
final class Stack extends CardLayout
{
    private ?Alignment $alignment = null;

    public function alignment(Alignment $alignment): self
    {
        $this->alignment = $alignment;

        return $this;
    }

    protected function holding(array $components): ColumnLayoutStack
    {
        return new ColumnLayoutStack($components, $this->alignment ?? Absent::Property);
    }
}
