<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Breadcrumb extends WireObject
{
    public function __construct(
        public string $title,
        public string|Absent $url = Absent::Property,
    ) {}
}
