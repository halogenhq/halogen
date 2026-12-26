<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class Auth extends WireObject
{
    public function __construct(
        public ?PanelUser $user,
        public Impersonation|Absent $impersonation = Absent::Property,
    ) {}
}
