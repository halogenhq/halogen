<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class CreatedAccessToken extends WireObject
{
    public function __construct(
        public string $plainText,
        public AccessTokenItem $token,
        public string|Absent $mcpUrl = Absent::Property,
    ) {}
}
