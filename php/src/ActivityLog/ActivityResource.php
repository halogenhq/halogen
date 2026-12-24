<?php

declare(strict_types=1);

namespace Halogen\ActivityLog;

use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Http\Catalog;
use Halogen\Http\ListTable;
use Halogen\Resource;
use Halogen\Table\DateFilter;
use Halogen\Table\Filter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/**
 * The entries as the Activity page lists them. No one registers it: the page reads the log for its user alone.
 *
 * @internal
 *
 * @extends resource<ActivityLogEntry>
 */
final class ActivityResource extends Resource
{
    public const string SLUG = 'activity';

    protected string $model = ActivityLogEntry::class;

    /**
     * @param  array<int|string, string>  $people  Who acted, by their keys.
     * @param  array<int|string, string>  $places  The resources and the pages whose entries the user reads, by their paths.
     * @param  array<int|string, string>  $events
     */
    public function __construct(private readonly array $people, private readonly array $places, private readonly array $events) {}

    public function slug(): string
    {
        return self::SLUG;
    }

    public function modelLabel(): string
    {
        return self::word('entry');
    }

    public function pluralModelLabel(): string
    {
        return self::word('title');
    }

    public function navigationLabel(): string
    {
        return self::word('title');
    }

    public function form(Columns $columns): Form
    {
        return Form::make([]);
    }

    public function table(Columns $columns): Table
    {
        return Table::make([
            TextColumn::make($columns->created_at)->label(self::word('column.time'))->since(),
            TextColumn::computed('actor', fn (): null => null)->label(self::word('column.actor')),
            TextColumn::computed('label', fn (): null => null)->label(self::word('column.event')),
            TextColumn::computed('resource_label', fn (): null => null)->label(self::word('column.resource')),
            TextColumn::make($columns->record_key)->label(self::word('column.record'))->searchable(),
        ])->filters([
            ...self::choices(SelectFilter::make($columns->user_id)->label(self::word('column.actor'))->searchable(), $this->people),
            ...self::choices(SelectFilter::make($columns->resource)->label(self::word('column.resource')), $this->places),
            ...self::choices(SelectFilter::make($columns->event)->label(self::word('column.event')), $this->events),
            DateFilter::make($columns->created_at)->label(self::word('column.time')),
        ])->paginated([25, 50, 100])->simplePaginate()->withoutSplitSearchTerms()
            ->searchPlaceholder(self::word('search'))->emptyStateHeading(self::word('empty'));
    }

    /** Its columns are the log's own, which no policy keeps from the page's user. */
    public function listed(): ListTable
    {
        $table = $this->resolveTable();

        return new ListTable($table, $table->columns, $table->filters, [], [(new Columns(ActivityLogEntry::class))->record_key], null, []);
    }

    /**
     * @param  array<int|string, string>  $options
     * @return list<Filter>
     */
    private static function choices(SelectFilter $filter, array $options): array
    {
        return $options === [] ? [] : [$filter->options($options)->multiple()];
    }

    private static function word(string $name): string
    {
        return Catalog::current()->message("activity.{$name}");
    }
}
