<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class OauthClientInfo extends WireObject
{
    public function __construct(
        public string $host,
        public string $name,
        public string|Absent $clientUri = Absent::Property,
        public string|Absent $logoUri = Absent::Property,
    ) {}
}
