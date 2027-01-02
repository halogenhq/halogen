<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Broadcasting\WriteAnnouncer;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\Field;
use Halogen\Http\Catalog;
use Halogen\Http\CellWrite;
use Halogen\Http\Failure;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTables;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordVersion;
use Halogen\Http\RecordWriter;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\Http\SavedRecord;
use Halogen\Http\StaleRecord;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Status;
use Halogen\Table\Column;
use Halogen\Table\Pagination;
use Halogen\Table\SelectColumn;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Uri;
use SortDirection;

/**
 * What a list asks for of its rows once it shows them.
 *
 * @internal
 */
final readonly class ListController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        private ResourceAccess $access,
        private ListTables $tables,
        private PanelResources $resources,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
        $this->access->authorize($this->resource, 'viewAny');
    }

    /** What an opened row shows of its record. */
    public function expansion(RecordEntries $entries, string $record): JsonResponse
    {
        $expansion = $this->resource->resolveTable()->expansion ?? abort(404);
        $found = RecordQuery::ofRoute($this->resource, $record)->firstOrFail();

        return response()->json($entries->content($this->resource, $expansion, $found))->header('Cache-Control', 'no-store');
    }

    /** Writes the column that a cell of the list, a card of its board, or a move on its calendar or its planner does. */
    public function updateColumn(Request $request, RecordWriter $writer, SavedRecord $saved, string $record, string $column): RedirectResponse
    {
        Failure::keepsStatus($request);
        $table = $this->tables->of($this->resource);
        $cell = CellWrite::of($table, $column) ?? abort(404);
        abort_if($table->declared->isReadOnly, 403);
        $found = RecordQuery::ofRoute($this->resource, $record)->firstOrFail();
        try {
            $saved->saved($this->resource, $writer->update($this->resource, $found, $request->request->all(), fn (Model $record): ?string => RecordVersion::seen($this->resource, $record, $request->headers->get('If-Match')), $cell));
        } catch (StaleRecord) {
            $this->tellChanged();
        }

        return $this->back($table->declared->pagination === Pagination::Scroll ? $record : null);
    }

    /** The related records that a select's cell offers, which are those of the form's field. */
    public function columnOptions(Request $request, RelatedRecords $related, string $column): JsonResponse
    {
        $select = array_find($this->tables->of($this->resource)->columns, fn (Column $one): bool => $one->name() === $column);
        abort_unless($select instanceof SelectColumn && $select->relation() !== null, 404);
        $field = array_find($this->resource->resolveForm()->fields, fn (Field $field): bool => $field->name() === $column);
        $offered = $field instanceof ChoosesRecords ? $field->relatedRecords() : null;
        abort_if($offered === null, 404);
        abort_unless($this->access->mayLetEdit($this->resource, $field), 403);

        return response()->json($related->page($offered, ListQuery::text($request->query('search')), ListQuery::whole($request->query('page')) ?? 1)->withQueryString());
    }

    public function reorder(Request $request, RecordWriter $writer, WriteAnnouncer $announcer): RedirectResponse
    {
        Failure::keepsStatus($request);
        $this->access->authorize($this->resource, 'reorder');
        $table = $this->tables->of($this->resource);
        abort_if($table->declared->isReadOnly, 403);
        abort_unless($table->isReorderable, 404);
        $position = $table->declared->position ?? abort(404);
        $isDescending = $table->declared->defaultSort[0]->direction === SortDirection::Descending;
        $tree = $table->tree;
        if ($tree === null) {
            /** @var array{keys: list<string>, key?: string|null} $sent */
            $sent = $request->validate(['keys' => ['required', 'list', "max:{$table->declared->maxSelectableRecords}"], 'keys.*' => ['string', 'distinct:strict'], 'key' => ['nullable', 'string']]);
            $write = fn (): bool => $writer->reorder($this->resource, $position->name(), $sent['keys'], $sent['key'] ?? null, $isDescending);
        } else {
            /** @var array{key: string, parent: string|null, before: string|null, version?: mixed} $move */
            $move = $request->validate(['key' => ['required', 'string'], 'parent' => ['present', 'nullable', 'string'], 'before' => ['present', 'nullable', 'string'], 'version' => ['nullable']]);
            $write = fn (): bool => $writer->move($this->resource, $tree, $position->name(), $move['key'], $move['parent'], $move['before'], fn (Model $record): ?string => RecordVersion::seen($this->resource, $record, $move['version'] ?? null), $isDescending, $table->declared->maxSelectableRecords);
        }
        try {
            if (! $announcer->gather($write)) {
                Notification::make(Catalog::current()->message('table.reorder.changed'))->status(Status::Danger)->send();
            }
        } catch (StaleRecord) {
            $this->tellChanged();
        }

        return $this->back();
    }

    private function tellChanged(): void
    {
        Notification::make(Catalog::current()->message('actions.changed_since_opened', ['label' => $this->resource->modelLabel()]))->status(Status::Danger)->send();
    }

    /** @param string|null $row The record that a list which scrolls reads again, in place of its first page. */
    private function back(?string $row = null): RedirectResponse
    {
        $back = redirect()->back(fallback: $this->resources->url($this->resource, 'index'));

        return $row === null ? $back : $back->setTargetUrl(Uri::of($back->getTargetUrl())->withQuery(['row' => $row])->value());
    }
}
