<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;

/**
 * A server of the panel that takes programs' tokens. An OAuth token is for one of them alone, and so is a consent.
 *
 * @internal
 */
enum Server: string
{
    case Mcp = 'mcp';
    case Api = 'api';

    /**
     * What the resource opens to it.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function access(Resource $resource): ProgramAccess
    {
        return match ($this) {
            self::Mcp => $resource->resolveAi(),
            self::Api => $resource->resolveApi(),
        };
    }

    /** The catalog's key of its name, at the panel's URL or under a tenant. */
    public function label(bool $isOfTenant): string
    {
        return 'oauth.consent.servers.'.($isOfTenant ? 'tenant_' : '').$this->value;
    }
}
