<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class ScreenOutput extends WireObject implements ToolOutput
{
    public function __construct(public ScreenView $screen) {}
}
