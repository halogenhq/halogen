<?php

declare(strict_types=1);

namespace Halogen\Table;

use Halogen\Schema\Absent;
use Halogen\Schema\ColumnLayoutPanel;

/** Its parts in a box under the rest of the card. */
final class Panel extends CardLayout
{
    private bool $isCollapsible = false;

    private bool $isCollapsed = false;

    /** The user opens and closes the box. */
    public function collapsible(): self
    {
        $this->isCollapsible = true;

        return $this;
    }

    /** Starts closed. */
    public function collapsed(): self
    {
        $this->isCollapsible = $this->isCollapsed = true;

        return $this;
    }

    protected function holding(array $components): ColumnLayoutPanel
    {
        return new ColumnLayoutPanel($components, collapsed: $this->isCollapsed ?: Absent::Property, collapsible: $this->isCollapsible ?: Absent::Property);
    }
}
