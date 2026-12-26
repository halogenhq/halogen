<?php

declare(strict_types=1);

namespace Halogen;

use Halogen\Http\RecordValues;
use Halogen\Http\RelatedCells;
use Halogen\Http\ResourceAccess;
use Halogen\I18n\Words;
use Halogen\Support\RecordKey;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\Relation;

/**
 * Names records of other resources to the user of the open panel. A plugin shows the record that its own row belongs to
 * with it, such as the owner of a file.
 */
final readonly class RecordLinks
{
    /** @internal */
    public function __construct(private PanelResources $resources, private ResourceAccess $access, private RelatedCells $cells, private RecordValues $values) {}

    /**
     * Those of the model that a polymorphic relation's type column names, by their keys. One query reads them.
     *
     * It leaves out a record that the user may not view, or that is outside the query of its resource, and every one of a
     * model that the panel has no resource of.
     *
     * @param  array<int, int|string>  $keys
     * @return array<int|string, RecordLink>
     */
    public function of(string $morph, array $keys): array
    {
        $model = Relation::getMorphedModel($morph) ?? $morph;
        $resource = $keys !== [] && is_a($model, Model::class, true) ? $this->resources->ofModel($model) : null;
        if ($resource === null) {
            return [];
        }
        $links = [];
        foreach ($this->cells->reached($resource, $keys) as $key => $record) {
            if ($this->access->reachesParent($resource, $record) && $this->access->allows($resource, 'view', $record)) {
                $links[$key] = new RecordLink(
                    $this->values->title($resource, $record) ?? (string) RecordKey::of($record->getRouteKey()),
                    Words::text($resource->modelLabel()),
                    $this->cells->page($resource, $record),
                );
            }
        }

        return $links;
    }
}
