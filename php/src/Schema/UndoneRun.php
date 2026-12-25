<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class UndoneRun extends WireObject
{
    public function __construct(
        public int $kept,
        public int $refused,
        public int $restored,
    ) {}
}
