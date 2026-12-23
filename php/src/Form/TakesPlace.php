<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\Map;
use Halogen\Support\Responsive;

/**
 * Where a component stands in the columns of what holds it.
 *
 * @internal
 */
trait TakesPlace
{
    /** @var Map<'full'|int>|Absent */
    private Map|Absent $columnSpan = Absent::Property;

    /** @var Map<int>|Absent */
    private Map|Absent $columnStart = Absent::Property;

    /** @var Map<int>|Absent */
    private Map|Absent $columnOrder = Absent::Property;

    /** @param int|array<string, int> $columns How many columns, or how many by the container's size, as in `['default' => 1, 'xl' => 2]`. */
    public function columnSpan(int|array $columns): static
    {
        $this->columnSpan = Responsive::counts($columns);

        return $this;
    }

    public function columnSpanFull(): static
    {
        $this->columnSpan = new Map(['default' => 'full']);

        return $this;
    }

    /** @param int|array<string, int> $start One column, or one by the container's size, as in `['default' => 1, 'xl' => 2]`. */
    public function columnStart(int|array $start): static
    {
        $this->columnStart = Responsive::counts($start);

        return $this;
    }

    /** @param int|array<string, int> $order One place, or one by the container's size, as in `['default' => 0, 'xl' => -1]`. */
    public function columnOrder(int|array $order): static
    {
        $this->columnOrder = Responsive::counts($order);

        return $this;
    }
}
