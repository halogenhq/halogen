<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ScreenOutput extends WireObject implements ToolOutput
{
    public function __construct(public ScreenView $screen) {}
}
