<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\Eloquent\RelatedColumn;
use Halogen\Entries\Entry;
use Halogen\Form\Field;
use Halogen\Form\OfferedRecords;
use Halogen\Resource;
use Halogen\Schema\Absent;
use Halogen\Schema\Action;
use Halogen\Schema\ActionGroup;
use Halogen\Schema\CardRole;
use Halogen\Schema\Color;
use Halogen\Schema\DefaultSort;
use Halogen\Schema\FiltersLayout;
use Halogen\Schema\Form;
use Halogen\Schema\Icon;
use Halogen\Schema\Infolist;
use Halogen\Schema\Map;
use Halogen\Schema\OptionModals;
use Halogen\Schema\Resource as Schema;
use Halogen\Schema\Table;
use Halogen\Schema\Width;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\ImageColumn;
use Halogen\Table\TextColumn;

/**
 * The resource as the wire describes it, with the fields and the columns that the user sees.
 *
 * @internal
 */
final readonly class ResourceSchema
{
    /** How many records a bulk action takes at once. */
    public const int MAX_SELECTED = 1000;

    // What a card shows under its title.
    private const int CARD_META = 2;

    /**
     * @param  Resource<*>  $resource
     * @param  list<Field>  $fields
     * @param  (Closure(Field, OfferedRecords): OptionModals)|null  $grant  What the user may open beside each choice of related records.
     * @param  list<Entry>|null  $entries  Those of the resource's infolist, on a page that shows it.
     */
    public function of(Resource $resource, array $fields, ListTable $table, ?Closure $grant = null, ?array $entries = null): Schema
    {
        return $this->schema($resource, $resource->resolveForm()->toSchema($fields, $grant), $this->table($table, $resource->resolveRecordTitle()?->name()), $entries === null ? null : $resource->resolveInfolist()?->toSchema($entries));
    }

    /**
     * The resource's table as another form chooses a record from it, with nothing that changes one.
     *
     * @param  Resource<*>  $resource
     */
    public function choosing(Resource $resource, ListTable $table): Schema
    {
        return $this->schema($resource, new Form(new Map(['default' => 1]), []), $this->table($table, $resource->resolveRecordTitle()?->name(), isChoosing: true));
    }

    /** @param Resource<*> $resource */
    private function schema(Resource $resource, Form $form, Table $table, ?Infolist $infolist = null): Schema
    {
        $model = new ($resource->model());

        return new Schema(
            form: $form,
            modelLabel: $resource->modelLabel(),
            navigationLabel: $resource->navigationLabel(),
            pluralModelLabel: $resource->pluralModelLabel(),
            recordRouteKeyName: $model->getRouteKeyName(),
            slug: $resource->slug(),
            table: $table,
            infolist: $infolist ?? Absent::Property,
            recordTitleAttribute: $resource->resolveRecordTitle()?->name() ?? Absent::Property,
        );
    }

    public static function action(string $name): Action
    {
        $label = Catalog::current()->message("actions.{$name}");

        return match ($name) {
            'delete' => new Action($label, $name, requiresConfirmation: true, color: Color::Danger, icon: Icon::Trash, modalWidth: Width::Md),
            'edit' => new Action($label, $name, requiresConfirmation: false, icon: Icon::Pencil),
            default => new Action($label, $name, requiresConfirmation: false, icon: Icon::Eye),
        };
    }

    private static function bulkDelete(): Action
    {
        return new Action(
            Catalog::current()->message('actions.delete'),
            'delete',
            requiresConfirmation: true,
            color: Color::Danger,
            deselectRecordsAfterCompletion: true,
            icon: Icon::Trash,
            modalWidth: Width::Md,
        );
    }

    private function table(ListTable $table, ?string $title, bool $isChoosing = false): Table
    {
        $columns = $table->columns;
        $sort = $table->defaultSort;
        $cards = $this->cards($columns, $title);

        return new Table(
            columns: array_map(fn (Column $column, int $at) => $column->toSchema($cards[$at] ?? Absent::Property), $columns, array_keys($columns)),
            defaultPaginationPageOption: RecordList::PER_PAGE[0],
            filters: array_map(fn (Filter $filter) => $filter->toSchema(), $table->filters),
            filtersFormColumns: new Map(['default' => 1, 'md' => 2, '2xl' => 3, '4xl' => 4]),
            filtersLayout: FiltersLayout::Dropdown,
            headerActions: [],
            maxSelectableRecords: self::MAX_SELECTED,
            paginationPageOptions: RecordList::PER_PAGE,
            recordActions: $isChoosing ? [] : [new ActionGroup([self::action('edit'), self::action('delete')])],
            toolbarActions: $isChoosing ? [] : [self::bulkDelete()],
            createAnother: $isChoosing ? Absent::Property : true,
            defaultSort: $sort === null ? Absent::Property : new DefaultSort($sort->name, $sort->descending),
            filtersFormWidth: Width::Sm,
            searchable: $table->searched() === [] ? Absent::Property : true,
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
        $titled = array_find_key($columns, fn (Column $column): bool => $title !== null && ! $column->column instanceof RelatedColumn && $column->name() === $title)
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
