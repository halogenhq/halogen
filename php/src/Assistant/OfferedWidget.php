<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Action\Input;
use Halogen\Widgets\Placement;

/**
 * A widget that the assistant's screens may show, with the filters that it reads.
 *
 * @internal
 *
 * @template TFilters of Input
 */
final readonly class OfferedWidget
{
    /**
     * @param  Placement<TFilters>  $placed
     * @param  class-string<Input>  $filters
     */
    public function __construct(public Placement $placed, public string $filters) {}

    public function name(): string
    {
        return $this->placed->widget()->name();
    }
}
