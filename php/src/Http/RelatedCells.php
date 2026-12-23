<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\RelatedColumn;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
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
    public function __construct(private PanelResources $resources, private ResourceAccess $access, private RelatedRecords $related, private RecordPeeks $peeks) {}

    /**
     * @param  \Halogen\Resource<Model>  $of
     * @param  list<Column>  $columns
     * @param  list<Model>  $records
     * @return array<int, array<string, CellState>> By the record's place, then by column.
     */
    public function of(Resource $of, array $columns, array $records): array
    {
        $cells = [];
        foreach ($columns as $column) {
            $source = $column->column;
            if ($column instanceof SelectColumn && $column->choosesRecords()) {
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
                url: ($column->linksToRelated && ! $resource->isSimple() ? $this->url($resource, $one) : null) ?? Absent::Property,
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

    /** @param \Halogen\Resource<Model> $resource */
    private function url(Resource $resource, Model $one): ?string
    {
        $parents = $resource->parentResource();

        return match (true) {
            $parents !== null && (($parent = $resource->parentOf($one)) === null || ! $this->access->allows($parents, 'view', $parent)) => null,
            $this->access->allows($resource, 'view', $one) => $this->resources->url($resource, 'show', $one, isAbsolute: true),
            $this->access->allows($resource, 'update', $one) => $this->resources->url($resource, 'edit', $one, isAbsolute: true),
            default => null,
        };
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
}
