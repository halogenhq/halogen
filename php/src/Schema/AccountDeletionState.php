<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class AccountDeletionState extends WireObject
{
    public function __construct(
        public string $url,
        public string|Absent $denial = Absent::Property,
    ) {}
}
