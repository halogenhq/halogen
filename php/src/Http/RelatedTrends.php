<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelResources;
use Halogen\Widgets\RelatedTrend;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\Relation;

/**
 * Reads what a sparkline draws, over the related records that the user reaches in their own resource.
 *
 * @internal
 */
final readonly class RelatedTrends
{
    public function __construct(private PanelResources $resources, private ResourceAccess $access) {}

    /**
     * Gives each record its figures under the trend's name, or none where the user may not list the related records.
     *
     * @param  list<Model>  $records
     */
    public function load(RelatedTrend $trend, array $records): bool
    {
        $relation = (new ($trend->model()))->{$trend->date->relation()}();
        $resource = $relation instanceof Relation ? $this->resources->ofModel($relation->getRelated()::class) : null;
        $isListed = $resource === null || $this->access->allows($resource, 'viewAny');
        $figures = $records === [] || ! $isListed ? [] : $trend->read($records, function (Builder $query) use ($resource): void {
            if ($resource !== null) {
                RecordEntries::keepReached($query, $resource->scopedQuery());
            }
        });
        foreach ($records as $at => $record) {
            $record->setAttribute($trend->name(), $figures[$at] ?? null);
            $record->syncOriginalAttribute($trend->name());
        }

        return $isListed;
    }
}
