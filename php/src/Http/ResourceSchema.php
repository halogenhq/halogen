<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\Page;
use Halogen\Ai\ProgramOperation;
use Halogen\Broadcasting\LivePages;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Form\Field;
use Halogen\Form\OfferedRecords;
use Halogen\Form\ShownForm;
use Halogen\I18n\Translations;
use Halogen\Icons\IconDrawings;
use Halogen\PanelDefinition;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\ActionItem;
use Halogen\Schema\Breadcrumb;
use Halogen\Schema\CardRole;
use Halogen\Schema\DefaultSort;
use Halogen\Schema\EntryStates;
use Halogen\Schema\Exporter;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\Form;
use Halogen\Schema\Importer;
use Halogen\Schema\Infolist;
use Halogen\Schema\Live;
use Halogen\Schema\Map;
use Halogen\Schema\OptionModals;
use Halogen\Schema\RecordActionState;
use Halogen\Schema\RecordClick;
use Halogen\Schema\RecordPeek;
use Halogen\Schema\Resource as Schema;
use Halogen\Schema\SortLevel;
use Halogen\Schema\Table;
use Halogen\Schema\TableGroup;
use Halogen\Schema\TableTree;
use Halogen\Schema\Width;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\FiltersFormPart;
use Halogen\Table\Group;
use Halogen\Table\ImageColumn;
use Halogen\Table\Pagination;
use Halogen\Table\Tab;
use Halogen\Table\TextColumn;

/**
 * The resource as the wire describes it, with the fields and the columns that the user sees.
 *
 * @internal
 */
final readonly class ResourceSchema
{
    // What a card shows under its title.
    private const int CARD_META = 2;

    public function __construct(private ResourceActions $actions, private ActionSchema $actionSchema, private ResourceAccess $access, private TransferSchema $transfers, private PanelDefinition $panel, private LivePages $live) {}

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  (Closure(Field, OfferedRecords): OptionModals)|null  $grant  What the user may open beside each choice of related records.
     * @param  list<Breadcrumb>  $breadcrumbs  The clusters that hold the resource.
     * @param  ViewedRecord|null  $viewed  What the resource's infolist shows of a record, with the drawings of its values' icons.
     * @param  Exporter|Absent|null  $exporter  In place of the resource's own.
     * @param  Map<RecordActionState>|null  $owner  What the actions over a manager's table are for the user on its owner.
     */
    public function of(Resource $resource, ShownForm $form, ListTable $table, ?Closure $grant = null, ?ViewedRecord $viewed = null, array $breadcrumbs = [], Exporter|Absent|null $exporter = null, ?Map $owner = null): Schema
    {
        $rows = $this->actionSchema->of($resource, $this->actions->ofRows($resource));
        $toolbar = $this->actionSchema->of($resource, $this->actions->ofToolbar($resource));
        // A page gets its header's actions apart from the table.
        $header = $resource instanceof ManagedResource ? $this->actionSchema->ofManager($resource, $owner ?? new Map) : [];

        $offered = $table->declared->emptyStateActions;
        $empty = $offered === [] ? [] : array_values(array_map(
            fn (BoundAction $action): string => $action->name,
            array_filter($this->actions->ofHeader($resource, Page::Index)->all(), fn (BoundAction $action): bool => $action->handler !== null && in_array($action->handler::class, $offered, true)),
        ));

        $infolist = $viewed->infolist ?? $resource->resolveInfolist()?->toSchema($this->access->form($resource, [], null)) ?? Absent::Property;
        $table = $table->withColumns($this->running($table->columns, $this->actions->ofRows($resource)));

        return $this->schema($resource, $resource->resolveForm()->toSchema($form, $grant), $this->table($table, $resource->resolveRecordTitle()?->name(), $rows, $toolbar, $header, $empty, isPage: ! $resource instanceof ManagedResource, exporter: $exporter ?? $this->transfers->exporter($resource), importer: $this->transfers->importer($resource), expansion: $this->expansion($resource, $table)), $infolist, $viewed?->states, $breadcrumbs);
    }

    /**
     * What a row of the resource's own list opens on. A relation manager's and a widget's rows have no URL that answers one.
     *
     * @param  \Halogen\Resource<*>  $resource
     */
    private function expansion(Resource $resource, ListTable $table): ?Infolist
    {
        return $resource instanceof ManagedResource ? null : $table->declared->expansion?->toSchema($this->access->form($resource, [], null));
    }

    /**
     * The columns whose cells run an action, each with the name that the rows give it.
     *
     * @param  list<Column>  $columns
     * @return list<Column>
     */
    private function running(array $columns, BoundActions $rows): array
    {
        return array_map(fn (Column $column): Column => $column instanceof TextColumn && $column->clickAction() !== null
            ? $column->running(array_find($rows->all(), fn (BoundAction $action): bool => $action->handler !== null && $column->clickAction() === $action->handler::class)?->name)
            : $column, $columns);
    }

    /**
     * The resource's table as another form chooses a record from it, with nothing that changes one.
     *
     * @param  Resource<*>  $resource
     */
    public function choosing(Resource $resource, ListTable $table): Schema
    {
        return $this->schema($resource, new Form(new Map(['default' => 1]), []), $this->table($table->asRows(), $resource->resolveRecordTitle()?->name(), [], [], [], isChoosing: true));
    }

    /**
     * The resource's table on another page, with no form and nothing on several records.
     *
     * @param  Resource<*>  $resource
     */
    public function inWidget(Resource $resource, ListTable $table, BoundActions $rows): Schema
    {
        return $this->schema($resource, new Form(new Map(['default' => 1]), []), $this->table($table, $resource->resolveRecordTitle()?->name(), $this->actionSchema->of($resource, $rows), [], []));
    }

    /**
     * What an AI client's card reads of the resource to draw one of its records.
     *
     * @param  Resource<*>  $resource
     */
    public function inCard(Resource $resource, ListTable $table, RecordPeek $peek): Schema
    {
        return $this->schema($resource, new Form(new Map(['default' => 1]), []), $this->table($table->only([]), null, [], [], []), $peek->infolist, $peek->states);
    }

    /**
     * @param  Resource<*>  $resource
     * @param  list<Breadcrumb>  $breadcrumbs
     */
    private function schema(Resource $resource, Form $form, Table $table, Infolist|Absent $infolist = Absent::Property, ?EntryStates $states = null, array $breadcrumbs = []): Schema
    {
        $model = new ($resource->model());
        $drawn = $states?->iconNodes;
        $autosave = $resource->autosave();
        $icons = [...IconDrawings::in($form, $table, $infolist)->entries ?? [], ...$drawn instanceof Map ? $drawn->entries : []];

        return new Schema(
            form: $form,
            modelLabel: $resource->modelLabel(),
            navigationLabel: $resource->navigationLabel(),
            pluralModelLabel: $resource->pluralModelLabel(),
            recordRouteKeyName: $model->getRouteKeyName(),
            slug: $resource->path(),
            table: $table,
            autosave: $autosave === null ? Absent::Property : $autosave * 1000,
            breadcrumbs: $breadcrumbs ?: Absent::Property,
            formActionsAreSticky: $resource->hasStickyFormActions() ?: Absent::Property,
            iconNodes: $icons === [] ? Absent::Property : new Map($icons),
            infolist: $infolist,
            lens: $resource->lens()->name ?? Absent::Property,
            maxContentWidth: $resource->maxContentWidth() ?? Absent::Property,
            openToAi: $resource->resolveAi()->opens(ProgramOperation::View) ?: Absent::Property,
            recordTitleAttribute: $resource->resolveRecordTitle()?->name() ?? Absent::Property,
            withoutRecordNavigation: $resource->hasRecordNavigation() && $resource->recordStore() === null ? Absent::Property : true,
        );
    }

    /**
     * @param  list<ActionItem>  $recordActions
     * @param  list<ActionItem>  $toolbarActions
     * @param  list<ActionItem>  $headerActions
     * @param  list<string>  $emptyStateActions
     */
    private function table(ListTable $table, ?string $title, array $recordActions, array $toolbarActions, array $headerActions, array $emptyStateActions = [], bool $isChoosing = false, bool $isPage = false, Exporter|Absent $exporter = Absent::Property, Importer|Absent $importer = Absent::Property, ?Infolist $expansion = null): Table
    {
        $columns = $table->columns;
        $declared = $table->declared;
        $sorts = array_map(fn (SortLevel $level): DefaultSort => new DefaultSort($level->name, $level->descending), $table->defaultSort());
        $cards = $this->cards($columns, $title);
        $names = array_map(fn (Column $column): string => $column->name(), $columns);
        $layout = $declared->layout($names);
        $filters = array_map(fn (Filter $filter): string => $filter->name, $table->filters);
        $parts = array_values(array_filter(array_map(fn (FiltersFormPart $part) => $part->toSchema($filters), $declared->filtersFormSchema)));

        return new Table(
            columns: array_map(fn (Column $column, int $at) => $column->toSchema($cards[$at] ?? Absent::Property), $columns, array_keys($columns)),
            defaultPaginationPageOption: $declared->defaultPageSize(),
            filters: array_map(fn (Filter $filter) => $filter->toSchema(), $table->filters),
            filtersFormColumns: $declared->filtersFormColumns ?? new Map(['default' => 1, 'md' => 2, '2xl' => 3, '4xl' => 4]),
            filtersLayout: $declared->filtersLayout,
            headerActions: $headerActions,
            locales: ($table->isTranslatable() ? Translations::current()->toSchema() : null) ?? Absent::Property,
            maxSelectableRecords: $declared->maxSelectableRecords,
            paginationPageOptions: $declared->pageSizes(),
            recordActions: $recordActions,
            toolbarActions: $toolbarActions,
            allPaginationPageOption: $declared->offersAllRecords ?: Absent::Property,
            board: $table->board?->toSchema() ?? Absent::Property,
            calendar: $table->calendar?->toSchema() ?? Absent::Property,
            clientSide: $declared->isClientSide && ! $isChoosing ?: Absent::Property,
            columnBorders: $declared->hasColumnBorders ?: Absent::Property,
            columnGroups: $declared->columnGroups($names) ?: Absent::Property,
            columnsLayout: $layout ?? Absent::Property,
            contentGrid: $declared->contentGrid ?? Absent::Property,
            countLimit: $declared->countLimit ?? Absent::Property,
            createAnother: $isChoosing || ! $declared->offersCreateAnother ? Absent::Property : true,
            defaultSort: $sorts[0] ?? Absent::Property,
            defaultSortThen: array_slice($sorts, 1) ?: Absent::Property,
            defaultGroup: ($group = $table->defaultGroup()) === null ? Absent::Property : new DefaultSort($group->name, $group->descending),
            defaultTab: $declared->defaultTab !== null && $table->tab(null)?->name === $declared->defaultTab ? $declared->defaultTab : Absent::Property,
            deferFilters: $declared->defersFilters ?? Absent::Property,
            density: $declared->density ?? Absent::Property,
            description: $declared->description ?? Absent::Property,
            emptyStateActions: $emptyStateActions ?: Absent::Property,
            emptyStateComponent: $declared->emptyState ?? Absent::Property,
            emptyStateDescription: $declared->emptyStateDescription ?? Absent::Property,
            emptyStateHeading: $declared->emptyStateHeading ?? Absent::Property,
            searchPlaceholder: $declared->searchPlaceholder ?? Absent::Property,
            emptyStateIcon: $declared->emptyStateIcon ?? Absent::Property,
            expansion: $expansion ?? Absent::Property,
            expandSingle: $expansion !== null && $declared->expandsSingle ?: Absent::Property,
            exporter: $exporter,
            extremePaginationLinks: $declared->hasExtremeLinks ?: Absent::Property,
            filtersFormMaxHeight: $declared->filtersFormMaxHeight ?? Absent::Property,
            filtersFormSchema: $parts === [] ? Absent::Property : $parts,
            filtersFormWidth: $declared->filtersFormWidth ?? ($declared->filtersLayout === FiltersLayout::Modal ? Width::Lg : Width::Sm),
            groups: array_map(fn (Group $group): TableGroup => $group->toSchema(), $table->groups) ?: Absent::Property,
            heading: $declared->heading ?? Absent::Property,
            importer: $importer,
            infiniteScroll: $declared->pagination === Pagination::Scroll ?: Absent::Property,
            lazyLoaded: $declared->isDeferred() && ! $isChoosing ?: Absent::Property,
            live: $isPage && $this->panel->isBroadcasting ? new Live($declared->refreshesAlone ?: Absent::Property) : Absent::Property,
            pollingInterval: $isChoosing || $isPage && $this->live->isConnected() || $declared->pollingSeconds === null ? Absent::Property : $declared->pollingSeconds * 1000,
            pollingToggle: $declared->pausesPolling && $declared->pollingSeconds !== null && ! $isChoosing ?: Absent::Property,
            readOnly: $declared->isReadOnly && $declared->readOnlyAbility !== null ?: Absent::Property,
            recordActionsPosition: $declared->recordActionsPosition ?? Absent::Property,
            recordClick: $declared->recordClick === null || $isChoosing || $declared->recordClick === RecordClick::Expand && $expansion === null ? Absent::Property : $declared->recordClick,
            reorderable: $table->isReorderable ?: Absent::Property,
            searchDebounce: $declared->searchDebounce ?? Absent::Property,
            searchLabels: $table->searchLabels ?? Absent::Property,
            searchOnBlur: $declared->searchesOnBlur ?: Absent::Property,
            searchable: $table->searched === [] ? Absent::Property : true,
            selectCurrentPageOnly: $declared->selectsCurrentPageOnly ?: Absent::Property,
            selectable: $declared->isSelectable ?: Absent::Property,
            striped: $declared->isStriped ?: Absent::Property,
            tabs: $table->tabs === [] ? Absent::Property : array_map(fn (Tab $tab) => $tab->toSchema(), $table->tabs),
            tree: $table->tree === null || $isChoosing ? Absent::Property : new TableTree($table->tree->maxDepth ?? Absent::Property),
            withoutPagination: $declared->pagination === Pagination::None ?: Absent::Property,
            withoutQueryPersistence: ! $declared->keepsQuery ?: Absent::Property,
            withoutStackedOnMobile: ! $declared->isStackedOnMobile ?: Absent::Property,
        );
    }

    /**
     * Where a narrow list, which shows each record as a card, puts the columns.
     *
     * @param  list<Column>  $columns
     * @return array<int, CardRole>
     */
    private function cards(array $columns, ?string $title): array
    {
        $placed = array_filter(array_map(fn (Column $column): ?CardRole => $column->card, $columns));
        if ($placed !== []) {
            return $placed;
        }
        $isBadge = fn (Column $column): bool => $column instanceof TextColumn && $column->isBadge;
        $titled = array_find_key($columns, fn (Column $column): bool => $title !== null && $column->column instanceof ModelColumn && $column->name() === $title)
            ?? array_find_key($columns, fn (Column $column): bool => $column instanceof TextColumn && ! $column->isBadge);
        $badged = array_find_key($columns, fn (Column $column, int $at): bool => $at !== $titled && $isBadge($column));
        $pictured = array_find_key($columns, fn (Column $column): bool => $column instanceof ImageColumn && ! $column->isToggledHidden);
        $cards = ($titled === null ? [] : [$titled => CardRole::Title]) + ($badged === null ? [] : [$badged => CardRole::Badge]) + ($pictured === null ? [] : [$pictured => CardRole::Image]);
        // The columns that follow the title say most about the record.
        $after = $titled === null ? 0 : $titled + 1;
        $order = [...array_slice(array_keys($columns), $after), ...array_slice(array_keys($columns), 0, $after)];
        $metas = array_slice(array_values(array_filter($order, fn (int $at): bool => ! isset($cards[$at]) && ! $columns[$at]->isToggledHidden && ! $columns[$at] instanceof ImageColumn)), 0, self::CARD_META);

        return $cards + array_fill_keys($metas, CardRole::Meta);
    }
}
