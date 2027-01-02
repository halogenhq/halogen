<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\Absent;
use Halogen\Schema\ContainerSize;
use Halogen\Schema\Flex as Schema;

/** Puts components side by side, and one over the other where the container is narrow. */
final class Flex extends Layout
{
    use HoldsComponents, LocksFields, TakesPlace;

    private ContainerSize|Absent $from = Absent::Property;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** The container's size from which they stand side by side. */
    public function from(ContainerSize $size): self
    {
        $this->from = $size;

        return $this;
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            children: $children,
            visibility: $this->shown->toSchema(),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
            from: $this->from,
        );
    }
}
