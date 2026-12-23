<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;

/**
 * The record of a users' resource as one of the panel's users, whose AI access an admin ends.
 *
 * @internal
 */
final readonly class MemberRecord
{
    public const string ABILITY = 'revokeAiAccess';

    public function __construct(private PanelResources $resources, private ResourceAccess $access, #[RouteParameter('resource')] private string $resource, #[RouteParameter('record')] private string $record) {}

    /** @param \Halogen\Resource<Model> $resource */
    public static function isOf(Resource $resource, PanelDefinition $panel): bool
    {
        $provider = config("auth.guards.{$panel->guard}.provider");

        return $resource->parentResource() === null && is_string($provider) && $resource->model() === config("auth.providers.{$provider}.model");
    }

    public function authorized(): Authenticatable&Model
    {
        /** @var \Halogen\Resource<Model> $resource */
        $resource = $this->resources->get($this->resource);
        $record = RecordQuery::ofRoute($resource, $this->record)->firstOrFail();
        $this->access->authorize($resource, 'view', $record);
        $this->access->authorize($resource, self::ABILITY, $record);

        return $record instanceof Authenticatable ? $record : abort(404);
    }
}
