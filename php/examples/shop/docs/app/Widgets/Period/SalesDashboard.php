<?php

declare(strict_types=1);

namespace Docs\Widgets\Period;

// #region widgets/dashboards/period-select
use Halogen\Dashboard;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;

/** @extends Dashboard<SalesFilters> */
final class SalesDashboard extends Dashboard
{
    protected string $filters = SalesFilters::class;

    public function ability(): string
    {
        return 'view-revenue';
    }

    public function filtersForm(Columns $filters): Form
    {
        return Form::make([
            Select::enum($filters->period)->label('Period')->nullable()->placeholder('Last 30 days'),
        ]);
    }

    public function widgets(): array
    {
        return [SalesOverview::class];
    }
}
// #endregion widgets/dashboards/period-select
