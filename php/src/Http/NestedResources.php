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
     * @template TResource of \Halogen\Resource<Model>
     *
     * @param  TResource  $resource
     * @param  string  $key  The parent's in the URL. One in the trash takes no visit.
     * @param  string|null  $above  That of the parent's own parent, for a page of a nested resource's record.
     * @return TResource
     */
    public function under(Resource $resource, string $key, ?string $above = null): Resource
    {
        if ($above !== null && $resource->parentResource() !== null) {
            $resource = $resource->inside($this->under($resource->parentResource(), $above));
        }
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
        return $this->find($this->resources->all(), $path);
    }

    /** The page whose `slug` on the wire is the path, such as `settings`, or `posts/6/seo` for a record's. */
    public function page(string $path): ?PageResource
    {
        return $this->find([...$this->resources->pages(), ...$this->resources->recordPages()], $path);
    }

    /**
     * @template TResource of \Halogen\Resource<Model>
     *
     * @param  array<TResource>  $resources
     * @return TResource|null
     */
    private function find(array $resources, string $path): ?Resource
    {
        foreach ($resources as $resource) {
            $keys = self::keys($resource, $path);
            if ($keys !== null) {
                return $keys === [] ? $resource : $this->under($resource, ...$keys);
            }
        }

        return null;
    }

    /**
     * The keys that the path has for the resource's parents, from the nearest. Null where the path is another's.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<string>|null
     */
    private static function keys(Resource $resource, string $path): ?array
    {
        $parent = $resource->parentResource();
        if ($parent === null) {
            return $resource->path() === $path ? [] : null;
        }
        $end = "/{$resource->slug()}";
        if (! str_ends_with($path, $end)) {
            return null;
        }
        $record = substr($path, 0, -strlen($end));
        $at = (int) strrpos($record, '/');
        $key = substr($record, $at + 1);
        $above = $key === '' ? null : self::keys($parent, substr($record, 0, $at));

        return $above === null ? null : [rawurldecode($key), ...$above];
    }
}
