<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Table\SelectFilter;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Halogen\Table\Sum;
use Halogen\Table\Table;
use Halogen\Table\TableSource;
use Halogen\Table\TextColumn;

/** @extends TableSource<Rate> */
final class RateSource extends TableSource
{
    /** @var (Closure(SourceQuery): SourcePage<Rate>)|null */
    public static ?Closure $answer = null;

    /** @var (Closure(Columns<Rate>): Table)|null */
    public static ?Closure $table = null;

    protected string $model = Rate::class;

    public function table(Columns $rate): Table
    {
        return self::$table === null ? Table::make([
            TextColumn::make($rate->service)->sortable()->searchable(),
            TextColumn::make($rate->price)->money('USD')->sortable()->summarize(Sum::make()),
            TextColumn::make($rate->days),
            TextColumn::make($rate->margin)->sortable()->searchable()->visibleFor('see-fee'),
            TextColumn::computed('speed', fn (Rate $rate): string => $rate->days === 1 ? 'Overnight' : 'Slow')->lazy(),
        ])->defaultSort($rate->price)->paginated([2, 3])->filters([SelectFilter::make($rate->days)->options(['1' => 'One', '3' => 'Three'])]) : (self::$table)($rate);
    }

    public function sortable(Columns $rate): array
    {
        return [$rate->service, $rate->price, $rate->margin];
    }

    public function isSearchable(): bool
    {
        return true;
    }

    public function filterable(): array
    {
        return ['days'];
    }

    public function records(SourceQuery $query): SourcePage
    {
        return self::$answer === null ? new SourcePage([], 0) : (self::$answer)($query);
    }
}
