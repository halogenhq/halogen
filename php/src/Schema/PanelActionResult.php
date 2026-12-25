<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class PanelActionResult extends WireObject
{
    public function __construct(public mixed $data) {}
}
