<?php

declare(strict_types=1);

namespace Halogen\Schema;

/** @internal */
final readonly class OauthAuthorizeProps extends WireObject
{
    protected const array SPREADS = ['sharedProps'];

    /**
     * @param  list<ConsentResource>  $resources
     * @param  list<ConsentScope>  $scopes
     * @param  list<string>  $selectedResources
     * @param  list<string>|Absent  $selectedTenants
     * @param  list<AiTenantOption>|Absent  $tenantOptions
     */
    public function __construct(
        public SharedProps $sharedProps,
        public OauthClientInfo $client,
        public bool $isStepUp,
        public string $redirectUri,
        public string $request,
        public array $resources,
        public array $scopes,
        public array $selectedResources,
        public OauthServer $server,
        public string $url,
        public array|Absent $selectedTenants = Absent::Property,
        public array|Absent $tenantOptions = Absent::Property,
    ) {}
}
