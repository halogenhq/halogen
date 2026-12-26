<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class MultiFactorAuthenticationProviderState extends WireObject
{
    /** @param  list<Action>|Absent  $actions */
    public function __construct(
        public string $id,
        public bool $isEnabled,
        public string $label,
        public array|Absent $actions = Absent::Property,
    ) {}
}
