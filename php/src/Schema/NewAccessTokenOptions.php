<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class NewAccessTokenOptions extends WireObject
{
    /**
     * @param  list<int>  $expiresInDays
     * @param  list<AiResourceOption>  $resources
     * @param  list<string>  $scopes
     * @param  list<AiTenantOption>|Absent  $tenants
     */
    public function __construct(
        public string $confirmUrl,
        public int $defaultExpiresInDays,
        public array $expiresInDays,
        public array $resources,
        public array $scopes,
        public array|Absent $tenants = Absent::Property,
    ) {}
}
