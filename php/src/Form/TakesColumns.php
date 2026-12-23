<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\GridDirection;
use Halogen\Schema\Map;
use Halogen\Support\Responsive;

/** @internal */
trait TakesColumns
{
    /** @var Map<int>|Absent */
    private Map|Absent $columns = Absent::Property;

    private GridDirection|Absent $gridDirection = Absent::Property;

    /** @param int|array<string, int> $columns As many of these as fit the container, or how many by its size, as in `['default' => 2, 'xl' => 4]`. */
    public function columns(int|array $columns): static
    {
        $this->columns = is_int($columns) ? Responsive::columns($columns) : Responsive::counts($columns);

        return $this;
    }

    /** Whether the options fill each row first, as they do unless set, or each column. */
    public function gridDirection(GridDirection $direction): static
    {
        $this->gridDirection = $direction;

        return $this;
    }
}
