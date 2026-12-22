<?php

declare(strict_types=1);

namespace Halogen\Schema;

final readonly class WidgetLink extends WireObject
{
    public function __construct(
        public string $label,
        public string $url,
    ) {}
}
