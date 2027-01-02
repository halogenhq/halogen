<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\CustomLayout as Schema;
use Halogen\Schema\Map;
use Halogen\Support\DrawnByHost;

/** Draws a component of the host's own around fields, each of which the component places in a slot. */
final class CustomLayout extends Layout implements DrawnByHost
{
    use HoldsComponents, LocksFields, TakesPlace;

    /**
     * @internal
     *
     * @var array<string, mixed>
     */
    public private(set) array $props = [];

    private function __construct(public readonly string $component) {}

    /** @param string $component The name that the host's asset module registers it under. */
    public static function make(string $component): self
    {
        return new self($component);
    }

    /** @param array<string, mixed> $props What the component takes, for any user to read. */
    public function props(array $props): self
    {
        $this->props = $props;

        return $this;
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(
            $children,
            $this->component,
            new Map($this->props),
            $this->shown->toSchema(),
            columnOrder: $this->columnOrder,
            columnSpan: $this->columnSpan,
            columnStart: $this->columnStart,
        );
    }
}
