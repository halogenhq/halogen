<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Closure;
use Halogen\Entries\Entry;
use Halogen\Files\RecordFiles;
use Halogen\Http\Catalog;
use Halogen\Http\FormChoices;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordList;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordSave;
use Halogen\Http\RecordValues;
use Halogen\Http\RecordWriter;
use Halogen\Http\RelatedRecords;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceSchema;
use Halogen\Http\StaleRecord;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Action;
use Halogen\Schema\Map;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\RecordModal;
use Halogen\Schema\Status;
use Halogen\Table\Filter;
use Halogen\Table\SelectFilter;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Inertia\Inertia;
use Inertia\OnceProp;
use Inertia\OptionalProp;
use Inertia\Response as Page;
use LogicException;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class ResourceController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        private PanelResources $resources,
        private ResourceAccess $access,
        private RecordForm $form,
        private RecordValues $values,
        private RecordWriter $writer,
        private RecordFiles $files,
        private ResourceSchema $schema,
        private ListTables $tables,
        private RelatedRecords $related,
        private FormChoices $choices,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function index(Request $request): Page
    {
        $this->access->authorize($this->resource, 'viewAny');
        $table = $this->tables->of($this->resource);
        $list = new RecordList($this->resource, $table, ListQuery::read($request, $table), $this->access, $this->values, $this->resources);

        return Inertia::render(PageComponent::ResourcesIndex->value, [
            'resource' => $this->resource(null, $table),
            'actionStates' => new Map,
            'canCreate' => fn (): bool => $this->access->allows($this->resource, 'create'),
            'footerWidgets' => [],
            'headerActions' => [],
            'headerWidgets' => [],
            'records' => $list->records(...),
            'query' => $list->query(...),
            'can' => $list->can(...),
            'recordActions' => $list->actions(...),
            'bulkActions' => $list->bulkActions(...),
            'recordVersions' => null,
            'pageSummaries' => null,
            'allSummaries' => null,
            'tabCounts' => null,
            'filters' => array_any($table->filters, fn (Filter $filter): bool => $filter instanceof SelectFilter && $filter->loadsOptions())
                ? fn (): array => array_map(fn (Filter $filter) => $filter->toSchema(), $this->related->loaded($table->filters))
                : null,
            'savedViews' => null,
            ...($this->resource->isSimple() ? ['simple' => true, 'recordModal' => $this->recordModal($request)] : []),
        ]);
    }

    public function create(): Page
    {
        $this->access->authorize($this->resource, 'create');

        return Inertia::render(PageComponent::ResourcesCreate->value, [
            'resource' => $this->resource(null, $this->tables->of($this->resource)),
            'actionStates' => new Map,
            'formActions' => new Map,
            'headerActions' => [],
            'optionLabels' => fn (): Map => $this->form->optionLabels($this->form->fields($this->resource, null), null),
        ]);
    }

    public function store(Request $request, RecordSave $save): Response
    {
        $record = $this->writer->create($this->resource, $this->form->validate($request, $this->resource, $save->record));
        $this->toast('resources.notifications.created', $record);
        if ($this->resource->isSimple()) {
            // The list's modal sent it, and creates another itself.
            return $this->back($this->url('index'));
        }

        return redirect($request->query->getBoolean('_another') ? $this->url('create') : $this->savedUrl($record));
    }

    public function show(string $record): Page
    {
        $found = $this->find($record);
        $this->access->authorize($this->resource, 'view', $found);
        $actions = ['edit' => $this->access->allows($this->resource, 'update', $found) ? new RecordActionState(url: $this->url('edit', $found)) : null];

        return Inertia::render(PageComponent::ResourcesView->value, [
            ...($this->infolistProps($found, $actions) ?? $this->recordProps($found, $actions)),
            'canView' => true,
        ]);
    }

    public function edit(string $record): Page
    {
        $found = $this->find($record);
        $this->access->authorize($this->resource, 'update', $found);
        $canView = $this->access->allows($this->resource, 'view', $found);

        return Inertia::render(PageComponent::ResourcesEdit->value, [
            ...$this->recordProps($found, [
                'view' => $canView ? new RecordActionState(url: $this->url('show', $found)) : null,
                'delete' => $this->access->allows($this->resource, 'delete', $found) ? new RecordActionState : null,
            ]),
            'canView' => $canView,
            'formActions' => new Map,
        ]);
    }

    public function update(Request $request, RecordSave $save): Response
    {
        $found = $save->record ?? throw new LogicException('The route of an update names its record.');
        try {
            $saved = $this->writer->update($this->resource, $found, $request);
        } catch (StaleRecord $stale) {
            Inertia::flash('conflict', json_decode((string) json_encode($stale->conflict, JSON_THROW_ON_ERROR), true));

            return $this->back($this->url('edit', $found));
        }
        $this->toast('resources.notifications.saved', $saved);
        if ($this->resource->isSimple()) {
            return $this->back($this->url('index'));
        }

        return redirect($this->savedUrl($saved));
    }

    public function destroy(string $record): RedirectResponse
    {
        $found = $this->find($record);
        $this->access->authorize($this->resource, 'delete', $found);
        $this->writer->delete($this->resource, $found);
        Notification::make(Catalog::current()->message('resources.deleted'))->status(Status::Success)->send();
        $list = $this->url('index');

        // The list keeps its page, and the record's own page is gone.
        return parse_url(url()->previous(), PHP_URL_PATH) === parse_url($list, PHP_URL_PATH) ? $this->back($list) : redirect($list);
    }

    /** What a simple resource's modal starts from, which the list asks for as it opens, or at once where its URL opens it. */
    private function recordModal(Request $request): Closure|OptionalProp
    {
        $key = $request->query('edit');
        $modal = fn (): RecordModal => is_string($key) ? $this->editModal($key) : $this->createModal();

        return is_string($key) || $request->query->has('create') ? $modal : Inertia::optional($modal);
    }

    private function createModal(): RecordModal
    {
        $this->access->authorize($this->resource, 'create');

        $fields = $this->form->fields($this->resource, null);

        return new RecordModal(...$this->files->ofForm($this->resource, null, $fields, []), optionLabels: $this->form->optionLabels($fields, null));
    }

    private function editModal(string $key): RecordModal
    {
        $record = $this->find($key);
        $this->access->authorize($this->resource, 'update', $record);
        $fields = $this->form->fields($this->resource, $record);

        $values = $this->values->form($this->resource, $record, $fields);

        return new RecordModal(
            ...$this->files->ofForm($this->resource, $record, $fields, $values->attributes),
            optionLabels: $this->form->optionLabels($fields, $record),
            record: $values,
        );
    }

    private function find(string $key): Model
    {
        return RecordQuery::ofRoute($this->resource, $key)->firstOrFail();
    }

    /**
     * Sent until the browser holds it. The key names what the user sees of it, since a policy may show them other fields.
     *
     * @param  list<Entry>|null  $entries
     */
    private function resource(?Model $record, ListTable $table, ?array $entries = null): OnceProp
    {
        $schema = $this->schema->of($this->resource, $this->form->fields($this->resource, $record), $table, $this->choices->grant(), $entries);

        return Inertia::once(fn () => $schema)->as("resource:{$schema->slug}:".hash('xxh128', json_encode($schema, JSON_THROW_ON_ERROR)));
    }

    /**
     * The View page of a resource that lays its records out in an infolist.
     *
     * @param  array<string, RecordActionState|null>  $actions
     * @return array<string, mixed>|null
     */
    private function infolistProps(Model $record, array $actions): ?array
    {
        $infolist = $this->resource->resolveInfolist();
        if ($infolist === null) {
            return null;
        }
        $entries = array_values(array_filter($infolist->entries, fn (Entry $entry): bool => $this->access->shows($this->resource, $entry, $record)));

        return [
            'resource' => $this->resource($record, $this->tables->of($this->resource), $entries),
            'record' => fn () => $this->values->infolist($this->resource, $record, $entries),
            ...$this->pageProps($actions),
        ];
    }

    /**
     * @param  array<string, RecordActionState|null>  $actions
     * @return array<string, mixed>
     */
    private function recordProps(Model $record, array $actions): array
    {
        $fields = $this->form->fields($this->resource, $record);
        $values = $this->values->form($this->resource, $record, $fields);

        return [
            'resource' => $this->resource($record, $this->tables->of($this->resource)),
            'record' => $values,
            'optionLabels' => fn (): Map => $this->form->optionLabels($fields, $record),
            ...$this->files->ofForm($this->resource, $record, $fields, $values->attributes),
            ...$this->pageProps($actions),
        ];
    }

    /**
     * @param  array<string, RecordActionState|null>  $actions
     * @return array<string, mixed>
     */
    private function pageProps(array $actions): array
    {
        return [
            'actionStates' => new Map(array_filter($actions)),
            'headerActions' => array_map(fn (string $name): Action => ResourceSchema::action($name), array_keys($actions)),
            'headerWidgets' => [],
            'footerWidgets' => [],
            'relationManagers' => [],
            'entryUrls' => new Map,
        ];
    }

    private function toast(string $message, Model $record): void
    {
        $toast = Notification::make(Str::ucfirst(Catalog::current()->message($message, ['label' => $this->resource->modelLabel()])))->status(Status::Success);
        $title = $this->values->title($this->resource, $record);
        if ($title !== null) {
            $toast->body($title);
        }
        if (! $this->resource->isSimple() && $this->reaches($record) && $this->access->allows($this->resource, 'view', $record)) {
            $toast->action(new Action(Catalog::current()->message('actions.view'), 'view', requiresConfirmation: false, url: $this->url('show', $record)));
        }
        $toast->send();
    }

    // A write may take the record out of the user's reach, whose pages are then a 404.
    private function savedUrl(Model $record): string
    {
        return match (true) {
            ! $this->reaches($record) => $this->url('index'),
            $this->access->allows($this->resource, 'update', $record) => $this->url('edit', $record),
            $this->access->allows($this->resource, 'view', $record) => $this->url('show', $record),
            default => $this->url('index'),
        };
    }

    private function reaches(Model $record): bool
    {
        return $this->resource->scopedQuery()->whereKey($record->getKey())->exists();
    }

    private function url(string $verb, ?Model $record = null): string
    {
        return $this->resources->url($this->resource, $verb, $record);
    }

    private function back(string $fallback): RedirectResponse
    {
        return redirect()->back(fallback: $fallback);
    }
}
