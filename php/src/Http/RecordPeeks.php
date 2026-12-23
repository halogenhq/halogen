<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\Page;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Entries\TextEntry;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Tenancy\Subscription;
use Illuminate\Database\Eloquent\Model;

/**
 * The URLs of the cards that show more of a related record, for a user who may view it in its own resource.
 *
 * @internal
 */
final readonly class RecordPeeks
{
    public function __construct(private PanelResources $resources, private ResourceAccess $access, private Subscription $subscription) {}

    /** Of an entry whose related record its infolist has loaded. */
    public function url(TextEntry $entry, Model $record): ?string
    {
        $source = $entry->column;
        $one = $entry->peeks && $source instanceof RelatedColumn ? $record->getAttribute($source->relation()) : null;
        $resource = $one instanceof Model ? $this->resources->ofModel($one::class) : null;
        $reached = $one instanceof Model ? $resource?->scopedQuery()->whereKey($one->getKey())->first() : null;

        return $resource === null || $reached === null ? null : $this->of($resource, $reached, $entry->peeked);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Model  $record  One that the resource's scope reaches.
     * @param  list<string>  $entries  Those to show, or all of them.
     */
    public function of(Resource $resource, Model $record, array $entries): ?string
    {
        if ($resource->resolveInfolist() === null || $resource->parentResource() !== null || ! $this->access->opens($resource, Page::View, $record) || ! $this->subscription->opens($resource)) {
            return null;
        }
        $query = implode('&', array_map(fn (string $entry): string => 'entries%5B%5D='.rawurlencode($entry), $entries));

        return $this->resources->url($resource, 'peek', $record, isAbsolute: true).($query === '' ? '' : "?{$query}");
    }
}
