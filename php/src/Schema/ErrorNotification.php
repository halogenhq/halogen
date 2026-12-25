<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class ErrorNotification extends WireObject
{
    public function __construct(
        public string $title,
        public string|Absent $body = Absent::Property,
    ) {}
}
