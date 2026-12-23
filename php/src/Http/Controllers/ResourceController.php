<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Closure;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\Page;
use Halogen\Http\ActionSchema;
use Halogen\Http\ActionStates;
use Halogen\Http\FormChoices;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Http\PanelNavigation;
use Halogen\Http\RecordEntries;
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
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\EntryStates;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\PageComponent;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\RecordModal;
use Halogen\Schema\RecordView;
use Halogen\Schema\Resource as Schema;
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
use Inertia\Support\Header;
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
        private ResourceSchema $schema,
        private ListTables $tables,
        private RelatedRecords $related,
        private ResourceActions $actions,
        private ActionSchema $actionSchema,
        private ActionStates $states,
        private SavedRecord $saved,
        private FormChoices $choices,
        private SubNavigation $subNavigation,
        private RecordEntries $entries,
        private PanelNavigation $navigation,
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
            ...$this->navigation->clusterProps($this->resource),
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
            ...$this->navigation->clusterProps($this->resource),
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
            ...$this->viewProps($request, $found),
            'canView' => true,
        ]);
    }

    /** What a View page shows, for a modal over the list. */
    public function recordView(string $record): JsonResponse
    {
        $found = $this->find($record);
        $this->access->authorize($this->resource, 'view', $found);
        $infolist = $this->resource->resolveInfolist();
        if ($infolist !== null) {
            $viewed = $this->entries->infolist($this->resource, $infolist, $found);
            $lazy = array_map(fn (string $section): EntryStates => $this->entries->section($this->resource, $infolist, $found, $section), array_combine($viewed->lazy, $viewed->lazy));

            return response()->json(new RecordView(
                entryUrls: $viewed->states->urls,
                record: $this->values->viewed($this->resource, $found, $viewed->states),
                resource: $this->schema->of($this->resource, $this->access->form($this->resource, [], $found), $this->tables->of($this->resource), viewed: $viewed),
                lazyEntries: $lazy === [] ? Absent::Property : new Map($lazy),
            ))->header('Cache-Control', 'no-store');
        }
        $fields = $this->form->fields($this->resource, $found);
        $states = $this->entries->form($this->resource, $this->resource->resolveForm()->entries(), $found, Operation::View);

        return response()->json(new RecordView(
            entryUrls: $states->urls,
            record: $this->values->form($this->resource, $found, $fields, $states->values->entries),
            resource: $this->schema->of($this->resource, $this->actionSchema->form($this->resource, $fields, $found), $this->tables->of($this->resource)),
            optionLabels: $this->form->optionLabels($fields, $found),
        ))->header('Cache-Control', 'no-store');
    }

    public function edit(string $record): InertiaResponse
    {
        $found = $this->find($record);
        $this->access->authorize($this->resource, 'update', $found);

        return Inertia::render(PageComponent::ResourcesEdit->value, [
            ...$this->recordProps($found, Page::Edit),
            'canView' => $this->access->allows($this->resource, 'view', $found),
            'formActions' => $this->resource->formLocked($found) === null ? $this->formActions($found) : new Map,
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

        return new RecordModal(downloadUrls: new Map, fileUrls: new Map, optionLabels: $this->form->optionLabels($this->form->fields($this->resource, null), null));
    }

    private function editModal(string $key): RecordModal
    {
        $record = $this->find($key);
        $this->access->authorize($this->resource, 'update', $record);
        $fields = $this->form->fields($this->resource, $record);
        $shown = $this->actionSchema->editForm($this->resource, $fields, $record);

        return new RecordModal(
            downloadUrls: new Map,
            fileUrls: new Map,
            optionLabels: $this->form->optionLabels($fields, $record),
            lockedForm: $shown->lockReason === null ? Absent::Property : $this->resource->resolveForm()->toSchema($shown),
            record: $this->values->form($this->resource, $record, $fields, $this->entries->form($this->resource, $this->resource->resolveForm()->entries(), $record, Operation::Edit)->values->entries),
        );
    }

    private function find(string $key): Model
    {
        return RecordQuery::ofRoute($this->resource, $key)->firstOrFail();
    }

    /**
     * Sent until the browser holds it. The key names what the user sees of it, since a policy may show them other fields.
     */
    private function resource(?Model $record, ListTable $table, Page $page = Page::View): OnceProp
    {
        $fields = $this->form->fields($this->resource, $record);
        $form = $record !== null && $page === Page::Edit ? $this->actionSchema->editForm($this->resource, $fields, $record) : $this->actionSchema->form($this->resource, $fields, $record);

        return $this->once($this->schema->of($this->resource, $form, $table, $this->choices->grant(), breadcrumbs: $this->navigation->breadcrumbs($this->resource)));
    }

    private function once(Schema $schema): OnceProp
    {
        return Inertia::once(fn () => $schema)->as("resource:{$schema->slug}:".hash('xxh128', json_encode($schema, JSON_THROW_ON_ERROR)));
    }

    /**
     * @param  list<BoundAction>  $others  What shows elsewhere on the page and runs on no record.
     * @return array<string, mixed>
     */
    private function headerProps(Page $page, ?Model $record, array $others = [], ?EntryStates $entries = null): array
    {
        $header = $this->actions->ofHeader($this->resource, $page);
        $actions = [...$header->all(), ...$others];
        $states = $this->states->of($this->resource, $actions, $record);
        $badges = $this->states->badges($actions, $states);

        $schema = $this->actionSchema->of($this->resource, $header);
        $drawn = $entries->iconNodes ?? Absent::Property;
        $icons = [...IconDrawings::in($schema, $states)->entries ?? [], ...$drawn instanceof Map ? $drawn->entries : []];

        return [
            'actionStates' => $states,
            'headerActions' => $schema,
            ...($icons === [] ? [] : ['iconNodes' => new Map($icons)]),
            ...($badges === null ? [] : ['actionBadges' => Inertia::defer($badges)]),
        ];
    }

    /** @return array<string, mixed> */
    private function recordProps(Model $record, Page $page): array
    {
        $fields = $this->form->fields($this->resource, $record);
        $states = $this->entries->form($this->resource, $this->resource->resolveForm()->entries(), $record, $page === Page::Edit ? Operation::Edit : Operation::View);

        return [
            'resource' => $this->resource($record, $this->tables->of($this->resource), $page),
            'record' => fn () => $this->values->form($this->resource, $record, $fields, $states->values->entries),
            'optionLabels' => fn (): Map => $this->form->optionLabels($fields, $record),
            ...$this->headerProps($page, $record, entries: $states),
            ...$this->tabs($record, $page),
            'headerWidgets' => [],
            'footerWidgets' => [],
            'relationManagers' => [],
            'downloadUrls' => new Map,
            'entryUrls' => $states->urls,
            'fileUrls' => new Map,
        ];
    }

    /** @return array<string, mixed> */
    private function viewProps(Request $request, Model $record): array
    {
        $infolist = $this->resource->resolveInfolist();
        if ($infolist === null) {
            return $this->recordProps($record, Page::View);
        }
        $viewed = $this->entries->infolist($this->resource, $infolist, $record);

        return [
            ...$this->headerProps(Page::View, $record),
            'resource' => $this->once($this->schema->of($this->resource, $this->access->form($this->resource, [], $record), $this->tables->of($this->resource), viewed: $viewed, breadcrumbs: $this->navigation->breadcrumbs($this->resource))),
            'record' => $this->values->viewed($this->resource, $record, $viewed->states),
            'entryUrls' => $viewed->states->urls,
            // Without a section to load, the page would hold an empty list where the contract has an object.
            ...(str_contains((string) $request->header(Header::PARTIAL_ONLY), 'lazyEntries') ? ['lazyEntries' => array_map(
                fn (string $section): OptionalProp => Inertia::optional(fn (): EntryStates => $this->entries->section($this->resource, $infolist, $record, $section)),
                array_combine($viewed->lazy, $viewed->lazy),
            )] : []),
            ...$this->tabs($record, Page::View),
            'headerWidgets' => [],
            'footerWidgets' => [],
            'relationManagers' => [],
        ];
    }

    /**
     * The record's pages, or else its cluster's.
     *
     * @return array<string, mixed>
     */
    private function tabs(Model $record, Page $page): array
    {
        return $this->resource->recordSubNavigation() === []
            ? ['subNavigation' => [], ...$this->navigation->clusterProps($this->resource)]
            : ['subNavigation' => $this->subNavigation->of($this->resource, $record, $page)];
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
