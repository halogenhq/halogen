<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\RelatedColumn;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\CellState;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/**
 * The page of a related record that a cell links to: its View page where the user may open it, or else its edit page.
 *
 * @internal
 */
final readonly class RelatedUrls
{
    public function __construct(private PanelDefinition $panel, private PanelResources $resources, private ResourceAccess $access) {}

    /**
     * @param  list<Column>  $columns
     * @param  list<Model>  $records
     * @return array<int, array<string, CellState>> By the record's place, then by column.
     */
    public function of(array $columns, array $records): array
    {
        $cells = [];
        if ($this->panel->renderer === null) {
            return $cells;
        }
        foreach ($columns as $column) {
            $source = $column->column;
            if (! $column instanceof TextColumn || ! $column->linksToRelated || ! $source instanceof RelatedColumn) {
                continue;
            }
            $related = array_filter(array_map(fn (Model $record): mixed => $record->getAttribute($source->relation()), $records), fn (mixed $one): bool => $one instanceof Model);
            $resource = $this->resources->ofModel($source->holder()::class);
            foreach ($resource === null || $resource->isSimple() || ! $resource->hasPages() ? [] : $this->urls($resource, $related) as $at => $url) {
                $cells[$at][$column->name()] = new CellState(url: $url);
            }
        }

        return $cells;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<int, Model>  $related
     * @return array<int, string>
     */
    private function urls(Resource $resource, array $related): array
    {
        $keys = array_map(fn (Model $one): int|string => RecordKey::of($one->getKey()), $related);
        // What its resource's scope leaves out has no page there.
        $parents = $resource->parentResource();
        $reached = $resource->scopedQuery()->with($parents === null ? [] : [(string) $resource->resolveParentRelationship()?->name()])->findMany(array_unique($keys))->getDictionary();
        $urls = array_map(fn (Model $one): ?string => match (true) {
            $parents !== null && (($parent = $resource->parentOf($one)) === null || ! $this->access->allows($parents, 'view', $parent)) => null,
            $this->access->allows($resource, 'view', $one) => $this->resources->url($resource, 'show', $one, isAbsolute: true),
            $this->access->allows($resource, 'update', $one) => $this->resources->url($resource, 'edit', $one, isAbsolute: true),
            default => null,
        }, $reached);

        return array_filter(array_map(fn (int|string $key): ?string => $urls[$key] ?? null, $keys));
    }
}
