<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Action\Page;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\CellState;
use Halogen\Support\RecordKey;
use Halogen\Table\Column;
use Halogen\Table\SelectColumn;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

/**
 * What a cell shows of a related record: its page, which is its View page where the user may open it or else its edit page,
 * its card, and the title of the one that a select chose.
 *
 * @internal
 */
final readonly class RelatedCells
{
    public function __construct(private PanelDefinition $panel, private PanelResources $resources, private ResourceAccess $access, private RelatedRecords $related, private RecordPeeks $peeks) {}

    /**
     * @param  \Halogen\Resource<Model>  $of
     * @param  list<Column>  $columns
     * @param  list<Model>  $records
     * @return array<int, array<string, CellState>> By the record's place, then by column.
     */
    public function of(Resource $of, array $columns, array $records): array
    {
        $cells = [];
        if ($this->panel->renderer === null) {
            return $cells;
        }
        foreach ($columns as $column) {
            $source = $column->column;
            if ($column instanceof SelectColumn && $column->relation() !== null) {
                foreach ($this->titles($of, $column->name(), $records) as $at => $title) {
                    $cells[$at][$column->name()] = new CellState(label: $title);
                }
            }
            if (! $column instanceof TextColumn || ! $column->linksToRelated && ! $column->peeks || ! $source instanceof RelatedColumn) {
                continue;
            }
            $related = array_filter(array_map(fn (Model $record): mixed => $record->getAttribute($source->relation()), $records), fn (mixed $one): bool => $one instanceof Model);
            $resource = $this->resources->ofModel($source->holder()::class);
            if ($resource === null || $related === []) {
                continue;
            }
            $keys = array_map(fn (Model $one): int|string => RecordKey::of($one->getKey()), $related);
            $shown = array_map(fn (Model $one): CellState => new CellState(
                peek: ($column->peeks ? $this->peeks->of($resource, $one, $column->peeked) : null) ?? Absent::Property,
                url: ($column->linksToRelated && ! $resource->isSimple() ? $this->page($resource, $one) : null) ?? Absent::Property,
            ), $this->reached($resource, $keys));
            foreach ($keys as $at => $key) {
                if (isset($shown[$key]) && $shown[$key] != new CellState) {
                    $cells[$at][$column->name()] = $shown[$key];
                }
            }
        }

        return $cells;
    }

    /**
     * Those of the records that the resource's scope keeps, by their keys.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  array<int, int|string>  $keys
     * @return array<Model>
     */
    private function reached(Resource $resource, array $keys): array
    {
        return $resource->scopedQuery()->with($resource->parentResource() === null ? [] : [(string) $resource->resolveParentRelationship()?->name()])->findMany(array_unique($keys))->getDictionary();
    }

    /**
     * The titles of the chosen records that the user lists.
     *
     * @param  \Halogen\Resource<Model>  $of
     * @param  list<Model>  $records
     * @return array<int, string>
     */
    private function titles(Resource $of, string $name, array $records): array
    {
        $field = array_find($of->resolveForm()->fields, fn (Field $field): bool => $field->name() === $name);
        $offered = $field instanceof ChoosesRecords ? $field->relatedRecords() : null;
        $keys = array_filter(array_map(fn (Model $record): mixed => $record->getAttribute($name), $records), fn (mixed $key): bool => is_int($key) || is_string($key));
        $keys = array_map(strval(...), $keys);
        $titles = $offered === null || $keys === [] ? [] : array_column($this->related->chosen($offered, array_values(array_unique($keys))), 'label', 'value');

        return array_filter(array_map(fn (string $key): ?string => $titles[$key] ?? null, $keys), is_string(...));
    }

    /**
     * Where the user opens each of the records.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  list<string>  $keys  Their route keys.
     * @return array<string, string> By route key, without a record that they can't open.
     */
    public function pages(Resource $resource, array $keys): array
    {
        $pages = [];
        foreach ($keys === [] ? [] : RecordQuery::whereRouteKeysIn($resource->reachedQuery(), $keys)->get() as $record) {
            $pages[(string) RecordKey::of($record->getRouteKey())] = $this->page($resource, $record);
        }

        return array_filter($pages, is_string(...));
    }

    /**
     * Where the user opens the record: its page, or else the form that they may save. A nested resource's is under its
     * parent's, whose policy answers first.
     *
     * @param  \Halogen\Resource<Model>  $resource
     */
    public function page(Resource $resource, Model $record): ?string
    {
        return match (true) {
            $this->panel->renderer === null || ! $resource->hasPages() || ! $this->access->reachesParent($resource, $record) => null,
            ! $resource->isSimple() && $this->access->opens($resource, Page::View, $record) => $this->resources->url($resource, 'show', $record, isAbsolute: true),
            $this->access->opens($resource, Page::Edit, $record) => $this->resources->url($resource, 'edit', $record, isAbsolute: true),
            default => null,
        };
    }
}
