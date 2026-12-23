<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Closure;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\Page;
use Halogen\Entries\Entry;
use Halogen\Files\RecordFiles;
use Halogen\Http\ActionSchema;
use Halogen\Http\ActionStates;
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
use Halogen\Http\ResourceActions;
use Halogen\Http\ResourceSchema;
use Halogen\Http\SavedRecord;
use Halogen\Http\StaleRecord;
use Halogen\Http\SubNavigation;
use Halogen\Icons\IconDrawings;
use Halogen\PanelResources;
use Halogen\Relations\ManagerTables;
use Halogen\Resource;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\RecordModal;
use Halogen\Schema\RecordView;
use Halogen\Table\Filter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Tab;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\Inertia;
use Inertia\OnceProp;
use Inertia\OptionalProp;
use Inertia\Response as InertiaResponse;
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
        private ResourceActions $actions,
        private ActionSchema $actionSchema,
        private ActionStates $states,
        private SavedRecord $saved,
        private FormChoices $choices,
        private SubNavigation $subNavigation,
        private ManagerTables $managers,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function index(Request $request): InertiaResponse
    {
        $this->access->authorize($this->resource, 'viewAny');
        $table = $this->tables->of($this->resource);
        $toolbar = $this->actions->ofToolbar($this->resource);
        $list = new RecordList($this->resource, $table, ListQuery::read($request, $table), $this->access, $this->values, $this->states, $this->actions->ofRows($this->resource), $toolbar);
        $pageActions = array_filter($toolbar->all(), fn (BoundAction $action): bool => $action->kind === ActionKind::Resource);

        return Inertia::render(PageComponent::ResourcesIndex->value, [
            'resource' => $this->resource(null, $table),
            ...$this->headerProps(Page::Index, null, array_values($pageActions)),
            'canCreate' => fn (): bool => $this->access->allows($this->resource, 'create'),
            'footerWidgets' => [],
            'headerWidgets' => [],
            'records' => $list->records(...),
            'query' => $list->query(...),
            'can' => $list->can(...),
            'recordActions' => $list->actions(...),
            'recordIconNodes' => $list->iconNodes(...),
            'bulkActions' => $list->bulkActions(...),
            'recordVersions' => $list->versions(...),
            'pageSummaries' => null,
            'allSummaries' => null,
            'tabCounts' => array_any($table->tabs, fn (Tab $tab): bool => $tab->countsRecords) ? Inertia::defer($list->tabCounts(...)) : null,
            'filters' => array_any($table->filters, fn (Filter $filter): bool => $filter instanceof SelectFilter && $filter->loadsOptions())
                ? fn (): array => array_map(fn (Filter $filter) => $filter->toSchema(), $this->related->loaded($table->filters))
                : null,
            'savedViews' => null,
            ...($this->resource->isSimple() ? ['simple' => true, 'recordModal' => $this->recordModal($request)] : []),
        ]);
    }

    public function create(): InertiaResponse
    {
        $this->access->authorize($this->resource, 'create');

        return Inertia::render(PageComponent::ResourcesCreate->value, [
            'resource' => $this->resource(null, $this->tables->of($this->resource)),
            ...$this->headerProps(Page::Create, null),
            'formActions' => $this->formActions(null),
            'optionLabels' => fn (): Map => $this->form->optionLabels($this->form->fields($this->resource, null), null),
        ]);
    }

    public function store(Request $request, RecordSave $save): Response
    {
        $record = $this->writer->create($this->resource, $this->form->validate($request, $this->resource, $save->record));
        $this->saved->toast($this->resource, 'resources.notifications.created', $record);
        if ($this->resource->isSimple()) {
            // The list's modal sent it, and creates another itself.
            return $this->back($this->url('index'));
        }

        return redirect($request->query->getBoolean('_another') ? $this->url('create') : $this->saved->url($this->resource, $record));
    }

    public function show(Request $request, string $record): InertiaResponse
    {
        $found = $this->find($record);
        $this->access->authorize($this->resource, 'view', $found);

        return Inertia::render(PageComponent::ResourcesView->value, [
            ...($this->infolistProps($request, $found) ?? $this->recordProps($request, $found, Page::View)),
            'canView' => true,
        ]);
    }

    /** What a View page shows, for a modal over the list. */
    public function recordView(string $record): JsonResponse
    {
        $found = $this->find($record);
        $this->access->authorize($this->resource, 'view', $found);
        $fields = $this->form->fields($this->resource, $found);
        $form = $this->actionSchema->form($this->resource, $fields, $found);
        $table = $this->tables->of($this->resource);
        $entries = $this->entries($found);
        if ($entries !== null) {
            $view = new RecordView(
                entryUrls: new Map,
                record: $this->values->infolist($this->resource, $found, $entries),
                resource: $this->schema->of($this->resource, $form, $table, entries: $entries),
            );
        } else {
            $values = $this->values->form($this->resource, $found, $fields);
            $view = new RecordView(
                ...$this->files->ofForm($this->resource, $found, $fields, $values->attributes),
                entryUrls: new Map,
                record: $values,
                resource: $this->schema->of($this->resource, $form, $table),
                optionLabels: $this->form->optionLabels($fields, $found),
            );
        }

        return response()->json($view)->header('Cache-Control', 'no-store');
    }

    public function edit(Request $request, string $record): InertiaResponse
    {
        $found = $this->find($record);
        $this->access->authorize($this->resource, 'update', $found);

        return Inertia::render(PageComponent::ResourcesEdit->value, [
            ...$this->recordProps($request, $found, Page::Edit),
            'canView' => $this->access->allows($this->resource, 'view', $found),
            'formActions' => $this->formActions($found),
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
        $this->saved->toast($this->resource, 'resources.notifications.saved', $saved);
        if ($this->resource->isSimple()) {
            return $this->back($this->url('index'));
        }

        return redirect($this->saved->url($this->resource, $saved));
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
        $schema = $this->schema->of($this->resource, $this->actionSchema->form($this->resource, $this->form->fields($this->resource, $record), $record), $table, $this->choices->grant(), $entries);

        return Inertia::once(fn () => $schema)->as("resource:{$schema->slug}:".hash('xxh128', json_encode($schema, JSON_THROW_ON_ERROR)));
    }

    /**
     * The View page of a resource that lays its records out in an infolist.
     *
     * @return array<string, mixed>|null
     */
    private function infolistProps(Request $request, Model $record): ?array
    {
        $entries = $this->entries($record);

        return $entries === null ? null : [
            'resource' => $this->resource($record, $this->tables->of($this->resource), $entries),
            'record' => fn () => $this->values->infolist($this->resource, $record, $entries),
            ...$this->pageProps($request, $record, Page::View),
        ];
    }

    /** @return list<Entry>|null Those of the infolist that the user sees, where the resource has one. */
    private function entries(Model $record): ?array
    {
        $infolist = $this->resource->resolveInfolist();

        return $infolist === null ? null : array_values(array_filter($infolist->entries, fn (Entry $entry): bool => $this->access->shows($this->resource, $entry, $record)));
    }

    /**
     * @param  list<BoundAction>  $others  What shows elsewhere on the page and runs on no record.
     * @return array<string, mixed>
     */
    private function headerProps(Page $page, ?Model $record, array $others = []): array
    {
        $header = $this->actions->ofHeader($this->resource, $page);
        $actions = [...$header->all(), ...$others];
        $states = $this->states->of($this->resource, $actions, $record);
        $badges = $this->states->badges($actions, $states);

        $schema = $this->actionSchema->of($this->resource, $header);
        $icons = IconDrawings::in($schema, $states);

        return [
            'actionStates' => $states,
            'headerActions' => $schema,
            ...($icons === null ? [] : ['iconNodes' => $icons]),
            ...($badges === null ? [] : ['actionBadges' => Inertia::defer($badges)]),
        ];
    }

    /** @return array<string, mixed> */
    private function recordProps(Request $request, Model $record, Page $page): array
    {
        $fields = $this->form->fields($this->resource, $record);
        $values = $this->values->form($this->resource, $record, $fields);

        return [
            'resource' => $this->resource($record, $this->tables->of($this->resource)),
            'record' => $values,
            'optionLabels' => fn (): Map => $this->form->optionLabels($fields, $record),
            ...$this->files->ofForm($this->resource, $record, $fields, $values->attributes),
            ...$this->pageProps($request, $record, $page),
        ];
    }

    /** @return array<string, mixed> */
    private function pageProps(Request $request, Model $record, Page $page): array
    {
        $header = $this->headerProps($page, $record);
        $tabs = $this->subNavigation->of($this->resource, $record, $page);
        $managers = $this->managers->props($request, $this->resource, $record, $page);
        $icons = IconDrawings::in($header['headerActions'], $header['actionStates'], $tabs, $managers['relationManagers']);

        return [
            ...$header,
            ...($icons === null ? [] : ['iconNodes' => $icons]),
            'subNavigation' => $tabs,
            'headerWidgets' => [],
            'footerWidgets' => [],
            ...$managers,
            'entryUrls' => new Map,
        ];
    }

    /** @return Map<RecordActionState> */
    private function formActions(?Model $record): Map
    {
        $form = $this->actionSchema->form($this->resource, $this->form->fields($this->resource, $record), $record);

        return $this->states->of($this->resource, $this->actions->ofForm($this->resource, $form, $record === null ? Operation::Create : Operation::Edit)->all(), $record);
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
