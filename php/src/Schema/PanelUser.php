<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class PanelUser extends WireObject
{
    public function __construct(
        public ?string $avatarUrl,
        public ?string $email,
        public int|string $id,
        public string $name,
    ) {}
}
