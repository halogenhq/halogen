<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Action\BoundAction;
use Halogen\Action\BoundActions;
use Halogen\Action\Page;
use Halogen\Broadcasting\LivePages;
use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Form\Field;
use Halogen\Form\OfferedRecords;
use Halogen\Form\ShownForm;
use Halogen\Icons\IconDrawings;
use Halogen\PanelDefinition;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\ActionItem;
use Halogen\Schema\Breadcrumb;
use Halogen\Schema\CardRole;
use Halogen\Schema\DefaultSort;
use Halogen\Schema\Exporter;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\Form;
use Halogen\Schema\Importer;
use Halogen\Schema\Infolist;
use Halogen\Schema\Live;
use Halogen\Schema\Map;
use Halogen\Schema\OptionModals;
use Halogen\Schema\Resource as Schema;
use Halogen\Schema\SortLevel;
use Halogen\Schema\Table;
use Halogen\Schema\Width;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\ImageColumn;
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

    public function __construct(private ResourceActions $actions, private ActionSchema $actionSchema, private TransferSchema $transfers, private PanelDefinition $panel, private LivePages $live) {}

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  (Closure(Field, OfferedRecords): OptionModals)|null  $grant  What the user may open beside each choice of related records.
     * @param  list<Breadcrumb>  $breadcrumbs  The clusters that hold the resource.
     * @param  ViewedRecord|null  $viewed  What the resource's infolist shows of a record, with the drawings of its values' icons.
     */
    public function of(Resource $resource, ShownForm $form, ListTable $table, ?Closure $grant = null, ?ViewedRecord $viewed = null, array $breadcrumbs = []): Schema
    {
        $rows = $this->actionSchema->of($resource, $this->actions->ofRows($resource));
        $toolbar = $this->actionSchema->of($resource, $this->actions->ofToolbar($resource));
        // A page gets its header's actions apart from the table.
        $header = $resource instanceof ManagedResource ? $this->actionSchema->offered($resource, $this->actions->ofHeader($resource, Page::Index)) : [];

        $offered = $table->declared->emptyStateActions;
        $empty = $offered === [] ? [] : array_values(array_map(
            fn (BoundAction $action): string => $action->name,
            array_filter($this->actions->ofHeader($resource, Page::Index)->all(), fn (BoundAction $action): bool => $action->handler !== null && in_array($action->handler::class, $offered, true)),
        ));

        return $this->schema($resource, $resource->resolveForm()->toSchema($form, $grant), $this->table($table, $resource->resolveRecordTitle()?->name(), $rows, $toolbar, $header, $empty, isPage: ! $resource instanceof ManagedResource, exporter: $this->transfers->exporter($resource), importer: $this->transfers->importer($resource)), $viewed, $breadcrumbs);
    }

    /**
     * The resource's table as another form chooses a record from it, with nothing that changes one.
     *
     * @param  Resource<*>  $resource
     */
    public function choosing(Resource $resource, ListTable $table): Schema
    {
        return $this->schema($resource, new Form(new Map(['default' => 1]), []), $this->table($table, $resource->resolveRecordTitle()?->name(), [], [], [], isChoosing: true));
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
     * @param  Resource<*>  $resource
     * @param  list<Breadcrumb>  $breadcrumbs
     */
    private function schema(Resource $resource, Form $form, Table $table, ?ViewedRecord $viewed = null, array $breadcrumbs = []): Schema
    {
        $model = new ($resource->model());
        $infolist = $viewed->infolist ?? Absent::Property;
        $drawn = $viewed?->states->iconNodes;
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
            recordTitleAttribute: $resource->resolveRecordTitle()?->name() ?? Absent::Property,
            withoutRecordNavigation: $resource->hasRecordNavigation() ? Absent::Property : true,
        );
    }

    /**
     * @param  list<ActionItem>  $recordActions
     * @param  list<ActionItem>  $toolbarActions
     * @param  list<ActionItem>  $headerActions
     * @param  list<string>  $emptyStateActions
     */
    private function table(ListTable $table, ?string $title, array $recordActions, array $toolbarActions, array $headerActions, array $emptyStateActions = [], bool $isChoosing = false, bool $isPage = false, Exporter|Absent $exporter = Absent::Property, Importer|Absent $importer = Absent::Property): Table
    {
        $columns = $table->columns;
        $declared = $table->declared;
        $sorts = array_map(fn (SortLevel $level): DefaultSort => new DefaultSort($level->name, $level->descending), $table->defaultSort());
        $cards = $this->cards($columns, $title);

        return new Table(
            columns: array_map(fn (Column $column, int $at) => $column->toSchema($cards[$at] ?? Absent::Property), $columns, array_keys($columns)),
            defaultPaginationPageOption: $declared->defaultPageSize(),
            filters: array_map(fn (Filter $filter) => $filter->toSchema(), $table->filters),
            filtersFormColumns: $declared->filtersFormColumns ?? new Map(['default' => 1, 'md' => 2, '2xl' => 3, '4xl' => 4]),
            filtersLayout: $declared->filtersLayout,
            headerActions: $headerActions,
            maxSelectableRecords: $declared->maxSelectableRecords,
            paginationPageOptions: $declared->pageSizes,
            recordActions: $recordActions,
            toolbarActions: $toolbarActions,
            createAnother: $isChoosing ? Absent::Property : true,
            defaultSort: $sorts[0] ?? Absent::Property,
            defaultSortThen: array_slice($sorts, 1) ?: Absent::Property,
            defaultTab: $declared->defaultTab !== null && $table->tab(null)?->name === $declared->defaultTab ? $declared->defaultTab : Absent::Property,
            emptyStateActions: $emptyStateActions ?: Absent::Property,
            emptyStateDescription: $declared->emptyStateDescription ?? Absent::Property,
            emptyStateHeading: $declared->emptyStateHeading ?? Absent::Property,
            searchPlaceholder: $declared->searchPlaceholder ?? Absent::Property,
            emptyStateIcon: $declared->emptyStateIcon ?? Absent::Property,
            exporter: $exporter,
            filtersFormWidth: $declared->filtersFormWidth ?? ($declared->filtersLayout === FiltersLayout::Modal ? Width::Lg : Width::Sm),
            importer: $importer,
            live: $isPage && $this->panel->isBroadcasting ? new Live($declared->refreshesAlone ?: Absent::Property) : Absent::Property,
            pollingInterval: $isChoosing || $isPage && $this->live->isConnected() || $declared->pollingSeconds === null ? Absent::Property : $declared->pollingSeconds * 1000,
            pollingToggle: $declared->pausesPolling && ! $isChoosing ?: Absent::Property,
            recordActionsPosition: $declared->recordActionsPosition ?? Absent::Property,
            searchLabels: $table->searchLabels ?? Absent::Property,
            searchable: $table->searched === [] ? Absent::Property : true,
            selectCurrentPageOnly: $declared->selectsCurrentPageOnly ?: Absent::Property,
            tabs: $table->tabs === [] ? Absent::Property : array_map(fn (Tab $tab) => $tab->toSchema(), $table->tabs),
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
