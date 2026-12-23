<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\Eloquent\Column as ModelColumn;
use Halogen\Form\Field;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\ActionItem;
use Halogen\Schema\CardRole;
use Halogen\Schema\DefaultSort;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\Map;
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

    public function __construct(private ResourceActions $actions, private ActionSchema $schema) {}

    /**
     * @param  \Halogen\Resource<*>  $resource
     * @param  list<Field>  $fields
     */
    public function of(Resource $resource, array $fields, ListTable $table): Schema
    {
        $model = new ($resource->model());

        return new Schema(
            form: $resource->resolveForm()->toSchema($fields),
            modelLabel: $resource->modelLabel(),
            navigationLabel: $resource->navigationLabel(),
            pluralModelLabel: $resource->pluralModelLabel(),
            recordRouteKeyName: $model->getRouteKeyName(),
            slug: $resource->slug(),
            table: $this->table($table, $resource->resolveRecordTitle()?->name(), $this->schema->of($resource, $this->actions->ofRows($resource)), $this->schema->of($resource, $this->actions->ofToolbar($resource))),
            recordTitleAttribute: $resource->resolveRecordTitle()?->name() ?? Absent::Property,
        );
    }

    /**
     * @param  list<ActionItem>  $recordActions
     * @param  list<ActionItem>  $toolbarActions
     */
    private function table(ListTable $table, ?string $title, array $recordActions, array $toolbarActions): Table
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
            headerActions: [],
            maxSelectableRecords: $declared->maxSelectableRecords,
            paginationPageOptions: $declared->pageSizes,
            recordActions: $recordActions,
            toolbarActions: $toolbarActions,
            createAnother: true,
            defaultSort: $sorts[0] ?? Absent::Property,
            defaultSortThen: array_slice($sorts, 1) ?: Absent::Property,
            defaultTab: $declared->defaultTab !== null && $table->tab(null)?->name === $declared->defaultTab ? $declared->defaultTab : Absent::Property,
            emptyStateDescription: $declared->emptyStateDescription ?? Absent::Property,
            emptyStateHeading: $declared->emptyStateHeading ?? Absent::Property,
            emptyStateIcon: $declared->emptyStateIcon ?? Absent::Property,
            filtersFormWidth: $declared->filtersFormWidth ?? ($declared->filtersLayout === FiltersLayout::Modal ? Width::Lg : Width::Sm),
            pollingInterval: $declared->pollingSeconds === null ? Absent::Property : $declared->pollingSeconds * 1000,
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
