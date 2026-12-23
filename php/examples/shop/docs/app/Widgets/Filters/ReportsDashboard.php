<?php

declare(strict_types=1);

namespace Docs\Widgets\Filters;

// #region widgets/dashboards/5
use App\Models\Product;
use Halogen\Dashboard;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateRangePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;

/** @extends Dashboard<ReportFilters> */
class ReportsDashboard extends Dashboard
{
    protected string $filters = ReportFilters::class;

    public function ability(): string
    {
        return 'view-revenue';
    }

    public function filtersForm(Columns $filters): Form
    {
        $product = new Columns(Product::class);

        return Form::make([
            DateRangePicker::make($filters->from, $filters->to)->label('Days')->withoutTime(),
            Select::relationship($product->category->name)
                ->label('Category')
                ->nullable()
                ->placeholder('Every category'),
        ])->columns(2);
    }

    public function widgets(): array
    {
        return [DailyRevenue::class, StockLevels::class];
    }
}
// #endregion widgets/dashboards/5
