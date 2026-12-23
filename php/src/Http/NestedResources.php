<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use LogicException;

/**
 * Keeps a nested resource to the parent record that a URL names, once the user may view that record.
 *
 * @internal
 */
final readonly class NestedResources
{
    public function __construct(private PanelResources $resources, private ResourceAccess $access) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  string  $key  The parent's in the URL. One in the trash takes no visit.
     * @return \Halogen\Resource<Model>
     */
    public function under(Resource $resource, string $key): Resource
    {
        $parent = $resource->parentResource() ?? throw new LogicException($resource::class.' is under no other resource.');
        $record = RecordQuery::ofRoute($parent, $key, isInTrash: false)->firstOrFail();
        $this->access->authorize($parent, 'view', $record);

        return $resource->under($record);
    }

    /**
     * The resource whose `slug` on the wire is the path, such as `meetups/6/agenda-items`.
     *
     * @return \Halogen\Resource<Model>|null
     */
    public function at(string $path): ?Resource
    {
        foreach ($this->resources->all() as $resource) {
            $parent = $resource->parentResource();
            if ($parent === null) {
                if ($resource->path() === $path) {
                    return $resource;
                }

                continue;
            }
            [$start, $end] = ["{$parent->path()}/", "/{$resource->slug()}"];
            $key = str_starts_with($path, $start) && str_ends_with($path, $end) ? substr($path, strlen($start), -strlen($end)) : '';
            if ($key !== '' && ! str_contains($key, '/')) {
                return $this->under($resource, rawurldecode($key));
            }
        }

        return null;
    }
}
