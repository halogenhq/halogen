<?php

declare(strict_types=1);

namespace App\Admin\Filters;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Grid;
use Halogen\Form\TextInput;
use Halogen\Table\FormFilter;
use Halogen\Table\Indicator;
use Illuminate\Database\Eloquent\Builder;

/** Posts that read in at least `min` and at most `max` minutes. */
final readonly class ReadingTime implements Input
{
    public function __construct(public ?int $min = null, public ?int $max = null) {}

    /**
     * The filter of every table that lists posts by how long they read.
     *
     * @return FormFilter<self>
     */
    public static function filter(): FormFilter
    {
        return FormFilter::make('reading_time', self::class, fn (Columns $minutes): array => [
            Grid::make()->columnSpanFull()->schema([
                TextInput::make($minutes->min)->label(__('From'))->integer()->minValue(1)->suffix(__('min')),
                TextInput::make($minutes->max)->label(__('To'))->integer()->minValue(1)->suffix(__('min')),
            ]),
        ])
            ->label(__('Reading time'))
            ->queryUsing(fn (Builder $query, self $asked) => $query
                ->when($asked->min !== null, fn (Builder $query) => $query->where('reading_time', '>=', $asked->min))
                ->when($asked->max !== null, fn (Builder $query) => $query->where('reading_time', '<=', $asked->max)))
            ->indicatorsUsing(fn (self $asked, Columns $minutes): array => [
                ...($asked->min === null ? [] : [Indicator::make(__('Reads in :minutes min or more', ['minutes' => $asked->min]))->removing($minutes->min)]),
                ...($asked->max === null ? [] : [Indicator::make(__('Reads in :minutes min or less', ['minutes' => $asked->max]))->removing($minutes->max)]),
            ]);
    }
}
