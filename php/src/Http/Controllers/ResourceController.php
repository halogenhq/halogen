<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Closure;
use Halogen\Action\ActionGroup;
use Halogen\Action\ActionKind;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\EditAction;
use Halogen\Action\Page;
use Halogen\ActivityLog\ActivityReader;
use Halogen\Ai\AccountAccess;
use Halogen\Broadcasting\LivePages;
use Halogen\Discussions\DiscussionAccess;
use Halogen\Discussions\DiscussionProp;
use Halogen\Files\RecordFiles;
use Halogen\Form\Field;
use Halogen\Http\ActionSchema;
use Halogen\Http\ActionStates;
use Halogen\Http\FormChoices;
use Halogen\Http\LazyValues;
use Halogen\Http\ListQuery;
use Halogen\Http\ListTable;
use Halogen\Http\ListTables;
use Halogen\Http\ListViews;
use Halogen\Http\MemberRecord;
use Halogen\Http\OptionalMerge;
use Halogen\Http\PanelNavigation;
use Halogen\Http\RecordEntries;
use Halogen\Http\RecordForm;
use Halogen\Http\RecordList;
use Halogen\Http\RecordNeighbours;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordSave;
use Halogen\Http\RecordValues;
use Halogen\Http\RecordWriter;
use Halogen\Http\RelatedItems;
use Halogen\Http\RelatedRecords;
use Halogen\Http\Reload;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\ResourceSchema;
use Halogen\Http\SavedRecord;
use Halogen\Http\StaleRecord;
use Halogen\Http\SubNavigation;
use Halogen\Http\ViewedRecord;
use Halogen\Icons\IconDrawings;
use Halogen\PanelDefinition;
use Halogen\PanelResources;
use Halogen\Relations\ManagerTables;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\AiAccessState;
use Halogen\Schema\EntryStates;
use Halogen\Schema\Map;
use Halogen\Schema\Operation;
use Halogen\Schema\PageComponent;
use Halogen\Schema\PageHeading;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\RecordModal;
use Halogen\Schema\RecordNavigation;
use Halogen\Schema\RecordView;
use Halogen\Schema\Resource as Schema;
use Halogen\Schema\ResourceRecord;
use Halogen\Schema\SavedViews;
use Halogen\Schema\SearchMode;
use Halogen\Table\Column;
use Halogen\Table\FieldsFilter;
use Halogen\Table\Filter;
use Halogen\Table\Pagination;
use Halogen\Table\SelectFilter;
use Halogen\Table\Tab;
use Halogen\Widgets\Context;
use Halogen\Widgets\NoFilters;
use Halogen\Widgets\WidgetProps;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Inertia\DeferProp;
use Inertia\Inertia;
use Inertia\MergeProp;
use Inertia\OnceProp;
use Inertia\OptionalProp;
use Inertia\Response as InertiaResponse;
use Inertia\Support\Header;
use LogicException;
use Symfony\Component\HttpFoundation\Response;

/** @internal */
final readonly class ResourceController
{
    private const array HEADER = ['headerActions', 'actionStates', 'actionBadges', 'iconNodes'];

    private const array WIDGETS = ['headerWidgets', 'footerWidgets', 'widget:*'];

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
        private RecordNeighbours $neighbours,
        private ManagerTables $managers,
        private WidgetProps $widgets,
        private RecordEntries $entries,
        private PanelNavigation $navigation,
        private RelatedItems $items,
        private ListViews $views,
        private LivePages $live,
        private DiscussionAccess $discussions,
        private DiscussionProp $discussion,
        private ActivityReader $activity,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function index(Request $request): InertiaResponse|RedirectResponse
    {
        $this->access->authorize($this->resource, 'viewAny');
        if (Reload::isOfShared($request, PageComponent::ResourcesIndex->value)) {
            return Inertia::render(PageComponent::ResourcesIndex->value);
        }
        $table = $this->tables->of($this->resource);
        $opening = $request->query->all() === [] && ! $request->headers->has(Header::PARTIAL_COMPONENT) && $this->views->isKept($table) ? $this->views->opening($this->resource, $table) : null;
        if ($opening !== null) {
            return redirect()->to("{$this->resources->url($this->resource, 'index')}?{$opening}");
        }
        $toolbar = $this->actions->ofToolbar($this->resource);
        $scrolls = $table->declared->pagination === Pagination::Scroll;
        // A full visit shows the list, whatever row the last write named.
        $row = $scrolls && $request->headers->has(Header::PARTIAL_COMPONENT) ? ListQuery::text($request->query('row')) : null;
        $list = new RecordList($this->resource, $table, ListQuery::read($request, $table), $this->access, $this->values, $this->states, $this->actions->ofRows($this->resource), $toolbar, row: $row);
        $read = fn (Closure $prop): Closure|DeferProp => $table->declared->isLazyLoaded ? Inertia::defer($prop) : $prop;
        // The next page's join those above them.
        $ofRows = fn (Closure $prop): Closure|DeferProp|MergeProp => $scrolls ? Inertia::merge($prop) : $read($prop);
        $isLazy = LazyValues::columns($table) !== [];
        $asks = fn (string ...$props): bool => Reload::asks($request, PageComponent::ResourcesIndex, ...$props);

        return Inertia::render(PageComponent::ResourcesIndex->value, $this->live->ofList($this->resource, [
            'resource' => fn (): OnceProp => $this->resource(null, $table),
            ...($asks('subNavigation', 'subNavigationBadges', ...self::HEADER) ? $this->aboveList($toolbar) : []),
            'canCreate' => fn (): bool => $this->access->allows($this->resource, 'create'),
            ...($asks(...self::WIDGETS) ? $this->widgetsOf($request, new Context(page: Page::Index, list: $list->query(...), resource: $this->resource)) : []),
            ...($asks('heading') ? $this->heading(Page::Index) : []),
            'records' => $scrolls ? Inertia::scroll($list->records(...), metadata: $list->scroll(...))->matchOn('data.'.(new ($this->resource->model()))->getKeyName()) : $read($list->records(...)),
            ...($isLazy ? ['lazyStates' => new OptionalMerge(fn (): Map => $list->lazyStates(array_slice(ListQuery::texts((array) $request->query('lazy')), 0, $table->declared->maxSelectableRecords)))] : []),
            ...($table->searchMode === SearchMode::Engine ? ['searchCapped' => $read($list->isSearchCapped(...))] : []),
            'groups' => $ofRows($list->groups(...)),
            ...(array_any($table->filters, fn (Filter $filter): bool => $filter instanceof FieldsFilter) ? ['filterIndicators' => $list->filterIndicators(...)] : []),
            ...($table->board === null ? [] : ['boardColumns' => $read($list->boardColumns(...))]),
            'query' => $read($list->query(...)),
            'can' => $ofRows($list->can(...)),
            'recordActions' => $ofRows($list->actions(...)),
            'recordIconNodes' => $ofRows($list->iconNodes(...)),
            ...($table->declared->recordUrl === null && $this->resource->hasEditPage() ? [] : ['recordUrls' => $ofRows($list->urls(...))]),
            'bulkActions' => $ofRows($list->bulkActions(...)),
            'recordVersions' => $ofRows($list->versions(...)),
            'pageSummaries' => $table->declared->isClientSide ? null : $read($list->pageSummaries(...)),
            'allSummaries' => ! $table->declared->isClientSide && array_any($table->columns, fn (Column $column): bool => $column->summarizers !== []) ? Inertia::defer($list->allSummaries(...), 'summaries') : null,
            'tabCounts' => array_any($table->tabs, fn (Tab $tab): bool => $tab->countsRecords) ? Inertia::defer($list->tabCounts(...)) : null,
            'filters' => array_any($table->filters, fn (Filter $filter): bool => $filter instanceof SelectFilter && $filter->loadsOptions())
                ? fn (): array => array_map(fn (Filter $filter) => $filter->toSchema(), $this->related->loaded($table->filters))
                : null,
            'savedViews' => $this->views->isKept($table) ? fn (): SavedViews => $this->views->shown($this->resource, $table) : null,
            ...($this->resource->isSimple() ? ['simple' => true, 'recordModal' => $this->recordModal($request)] : []),
        ]));
    }

    /** @return array<string, mixed> The tabs over the list and what runs on no record. */
    private function aboveList(BoundActions $toolbar): array
    {
        if ($this->access->isGuest()) {
            return self::withoutActions();
        }
        // A nested list is a page of its parent.
        [$parents, $parent] = [$this->resource->parentResource(), $this->resource->parentRecord()];
        $tabs = $parents === null || $parent === null ? $this->navigation->listProps($this->resource) : $this->subNavigation->props($parents, $parent, $this->resource::class);
        $header = $this->headerProps(Page::Index, null, array_values(array_filter($toolbar->all(), fn (BoundAction $action): bool => $action->kind === ActionKind::Resource)));
        $icons = IconDrawings::in($header['headerActions'], $header['actionStates'], $tabs['subNavigation'] ?? []);

        return [...$tabs, ...$header, ...($icons === null ? [] : ['iconNodes' => $icons])];
    }

    /** @return array{heading?: PageHeading} */
    private function heading(Page $page, ?Model $record = null): array
    {
        $label = $page === Page::Index ? $this->resource->lens()?->shownLabel() : null;
        $heading = match (true) {
            $label !== null => new PageHeading(breadcrumb: $label, title: $label),
            $record !== null => $this->resource->recordHeading($page, $record),
            default => $this->resource->pageHeading($page),
        };

        return $heading === null ? [] : ['heading' => $heading];
    }

    public function create(Request $request): InertiaResponse
    {
        $this->access->authorize($this->resource, 'create');
        $this->items->authorizeNew($this->resource);
        $fields = $this->form->starting($this->resource, $request->query->all()['fill'] ?? null);
        $tabs = $this->navigation->clusterProps($this->resource);
        $header = $this->headerProps(Page::Create, null);
        $icons = IconDrawings::in($header['headerActions'], $header['actionStates'], $tabs['subNavigation'] ?? []);

        return Inertia::render(PageComponent::ResourcesCreate->value, [
            'resource' => $this->once($this->schema->of($this->resource, $this->actionSchema->form($this->resource, $fields, null), $this->tables->of($this->resource), $this->choices->grant(), breadcrumbs: $this->navigation->breadcrumbs($this->resource))),
            ...$tabs,
            ...$header,
            ...($icons === null ? [] : ['iconNodes' => $icons]),
            ...$this->heading(Page::Create),
            'formActions' => $this->formActions(null),
            'optionLabels' => fn (): Map => $this->form->optionLabels($fields, null),
        ]);
    }

    public function store(Request $request, RecordSave $save): Response
    {
        $record = $this->writer->create($this->resource, $this->form->validate($request->all(), $this->resource, $save->record));
        $this->saved->created($this->resource, $record);
        if ($this->resource->isSimple()) {
            // The list's modal sent it, and creates another itself.
            return $this->back($this->url('index'));
        }

        return redirect($request->query->getBoolean('_another') ? $this->url('create') : $this->saved->createdUrl($this->resource, $record));
    }

    public function show(Request $request, string $record, PanelDefinition $panel, Container $container): InertiaResponse
    {
        abort_unless($this->resource->hasViewPage(), 404);
        $found = $this->find($record);
        $this->access->authorize($this->resource, 'view', $found);

        return Inertia::render(PageComponent::ResourcesView->value, [
            ...$this->viewProps($request, $found),
            ...(Reload::asks($request, PageComponent::ResourcesView, 'hasActivity', 'activity', 'activityUrl') ? $this->activity->props($request, $this->resource, $found) : []),
            'canView' => true,
            // Null for a viewer who may not end the user's access.
            ...($found instanceof Authenticatable && $panel->programs->keepAccess() && MemberRecord::isOf($this->resource, $panel) ? ['aiAccess' => fn (): ?AiAccessState => $this->access->allows($this->resource, MemberRecord::ABILITY, $found)
                ? $container->make(AccountAccess::class)->ofRecord($found, url($this->url('show', $found)))
                : null] : []),
        ]);
    }

    /** What a View page shows, for a modal over the list. */
    public function recordView(string $record): JsonResponse
    {
        abort_unless($this->resource->hasViewPage(), 404);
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
        $values = $this->values->form($this->resource, $found, $fields, $states->values->entries);

        return response()->json(new RecordView(
            ...$this->files->ofForm($this->resource, $found, $fields, $values->attributes),
            entryUrls: $states->urls,
            record: $values,
            resource: $this->schema->of($this->resource, $this->actionSchema->form($this->resource, $fields, $found), $this->tables->of($this->resource)),
            optionLabels: $this->form->optionLabels($fields, $found),
        ))->header('Cache-Control', 'no-store');
    }

    public function edit(Request $request, string $record): InertiaResponse
    {
        abort_unless($this->resource->hasEditPage(), 404);
        $found = $this->find($record);
        $this->access->authorize($this->resource, 'update', $found);

        $props = $this->recordProps($request, $found, Page::Edit);

        return Inertia::render(PageComponent::ResourcesEdit->value, [
            ...$props,
            ...(isset($props['record']) ? $this->live->ofRecord($this->resource, $found, $props['record']) : []),
            'canView' => $this->access->opens($this->resource, Page::View, $found),
            'formActions' => fn (): Map => $this->form->isLocked($this->resource, $found) ? new Map : $this->formActions($found),
        ]);
    }

    public function update(Request $request, RecordSave $save): Response
    {
        $found = $save->record ?? throw new LogicException('The route of an update names its record.');
        try {
            $edit = $this->resource->isSimple() ? ActionGroup::within($this->resource->resolveTable()->recordActions, EditAction::class)[0] ?? null : null;
            $saved = $this->writer->update($this->resource, $found, $request->all(), write: $edit?->write);
        } catch (StaleRecord $stale) {
            Inertia::flash('conflict', json_decode((string) json_encode($stale->conflict, JSON_THROW_ON_ERROR), true));

            return $this->back($this->url('edit', $found));
        }
        $isAutosave = $request->query->getBoolean('_autosave');
        // The bar of the form tells of an automatic save.
        if (! $isAutosave) {
            $this->saved->saved($this->resource, $saved);
        }
        if ($this->resource->isSimple()) {
            return $this->back($this->url('index'));
        }

        $list = self::list($request);

        return redirect($this->saved->savedUrl($this->resource, $saved, $list === null ? [] : ['list' => $list], isPartial: $isAutosave || $request->query->getBoolean('_section')));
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
        abort_unless($this->resource->hasEditPage(), 404);
        $record = $this->find($key);
        $this->access->authorize($this->resource, 'update', $record);
        $fields = $this->form->fields($this->resource, $record);
        $shown = $this->actionSchema->editForm($this->resource, $fields, $record);
        $entries = $this->entries->form($this->resource, $this->resource->resolveForm()->entries(), $record, Operation::Edit);
        $values = $this->values->form($this->resource, $record, $fields, $entries->values->entries);

        return new RecordModal(
            ...$this->files->ofForm($this->resource, $record, $fields, $values->attributes),
            optionLabels: $this->form->optionLabels($fields, $record),
            lockedForm: $shown->isLocked ? $this->resource->resolveForm()->toSchema($shown) : Absent::Property,
            record: $values,
        );
    }

    /** @return array<string, mixed> The header of a page that a guest reads. */
    private static function withoutActions(): array
    {
        return ['headerActions' => [], 'actionStates' => new Map];
    }

    /**
     * A widget may read what no policy of the page's decides on, so a guest has none.
     *
     * @param  Context<NoFilters>  $context
     * @return array<string, mixed>
     */
    private function widgetsOf(Request $request, Context $context): array
    {
        return $this->access->isGuest() ? ['headerWidgets' => [], 'footerWidgets' => []] : $this->widgets->ofResource($request, $this->resource, $context);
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
        $isShown = self::asks($request, $page, 'record', 'downloadUrls', 'fileUrls', 'fileDetails', 'entryUrls', 'iconNodes');
        $fields = $isShown || self::asks($request, $page, 'optionLabels') ? $this->form->fields($this->resource, $record) : [];

        return [
            'resource' => fn (): OnceProp => $this->resource($record, $this->tables->of($this->resource), $page),
            'optionLabels' => fn (): Map => $this->form->optionLabels($fields, $record),
            ...$this->pageProps($request, $record, $page, $isShown ? $this->shown($record, $fields, $page) : []),
        ];
    }

    /**
     * What the form shows of the record.
     *
     * @param  list<Field>  $fields
     * @return array<string, mixed>
     */
    private function shown(Model $record, array $fields, Page $page): array
    {
        $states = $this->entries->form($this->resource, $this->resource->resolveForm()->entries(), $record, $page === Page::Edit ? Operation::Edit : Operation::View);
        $values = $this->values->form($this->resource, $record, $fields, $states->values->entries);

        return ['record' => $values, ...$this->files->ofForm($this->resource, $record, $fields, $values->attributes), ...self::entries($states)];
    }

    /** @return array<string, mixed> */
    private static function entries(EntryStates $states): array
    {
        return ['entryUrls' => $states->urls, ...($states->iconNodes instanceof Map ? ['iconNodes' => $states->iconNodes] : [])];
    }

    private static function asks(Request $request, Page $page, string ...$props): bool
    {
        return Reload::asks($request, $page === Page::Edit ? PageComponent::ResourcesEdit : PageComponent::ResourcesView, ...$props);
    }

    /** @return array<string, mixed> */
    private function viewProps(Request $request, Model $record): array
    {
        $infolist = $this->resource->resolveInfolist();
        if ($infolist === null) {
            return $this->recordProps($request, $record, Page::View);
        }
        $viewed = proxy(ViewedRecord::class, fn (): ViewedRecord => $this->entries->infolist($this->resource, $infolist, $record));

        return [
            'resource' => fn (): OnceProp => $this->once($this->schema->of($this->resource, $this->access->form($this->resource, [], $record), $this->tables->of($this->resource), viewed: $viewed, breadcrumbs: $this->navigation->breadcrumbs($this->resource))),
            'record' => fn (): ResourceRecord => $this->values->viewed($this->resource, $record, $viewed->states),
            // Without a section to load, the page would hold an empty list where the contract has an object.
            ...(str_contains((string) $request->header(Header::PARTIAL_ONLY), 'lazyEntries') ? ['lazyEntries' => array_map(
                fn (string $section): OptionalProp => Inertia::optional(fn (): EntryStates => $this->entries->section($this->resource, $infolist, $record, $section)),
                array_combine($viewed->lazy, $viewed->lazy),
            )] : []),
            ...$this->pageProps($request, $record, Page::View, self::asks($request, Page::View, 'entryUrls', 'iconNodes') ? self::entries($viewed->states) : []),
        ];
    }

    /**
     * @param  array<string, mixed>  $shown  What the page shows of the record, with the drawings of its icons.
     * @return array<string, mixed>
     */
    private function pageProps(Request $request, Model $record, Page $page, array $shown): array
    {
        $around = self::asks($request, $page, 'subNavigation', 'subNavigationBadges', 'relationManagers', 'relationManagersCombined', 'relationManagerBadges', 'relationManager:*', ...self::HEADER)
            ? ($this->access->isGuest() ? [...self::withoutActions(), 'relationManagers' => []] : [...$this->headerProps($page, $record), ...$this->tabs($record, $page), ...$this->managers->props($request, $this->resource, $record, $page)])
            : [];
        $drawn = $shown['iconNodes'] ?? null;
        $icons = [
            ...IconDrawings::in($around['headerActions'] ?? [], $around['actionStates'] ?? [], $around['subNavigation'] ?? [], $around['relationManagers'] ?? [])->entries ?? [],
            ...$drawn instanceof Map ? $drawn->entries : [],
        ];

        return [
            ...$shown,
            ...$around,
            ...($icons === [] ? [] : ['iconNodes' => new Map($icons)]),
            ...(self::asks($request, $page, 'heading') ? $this->heading($page, $record) : []),
            ...(self::asks($request, $page, ...self::WIDGETS) ? $this->widgetsOf($request, new Context(page: $page, subject: $record, resource: $this->resource)) : []),
            ...(self::asks($request, $page, 'discussion') && ! $this->access->isGuest() ? $this->discussion->of($this->discussions->ofRecord($this->resource, $record)) : []),
            ...$this->neighbours($request, $record, $page),
        ];
    }

    /** The query string of the list that the record's page was opened from. Laravel reads an empty one, the list as it opens, as null. */
    private static function list(Request $request): ?string
    {
        $list = $request->query->all()['list'] ?? '';

        return $request->query->has('list') && is_string($list) ? $list : null;
    }

    /** @return array{recordNavigation?: OptionalProp} */
    private function neighbours(Request $request, Model $record, Page $page): array
    {
        $list = self::list($request);

        return $list !== null && $this->resource->hasRecordNavigation() && $this->resource->recordStore() === null
            ? ['recordNavigation' => Inertia::optional(fn (): ?RecordNavigation => $this->neighbours->of($this->resource, $record, $list, $page === Page::Edit ? 'update' : 'view'))]
            : [];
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
            : $this->subNavigation->props($this->resource, $record, $page);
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
