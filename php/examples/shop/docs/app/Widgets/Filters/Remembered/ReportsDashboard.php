<?php

declare(strict_types=1);

namespace Docs\Widgets\Filters\Remembered;

use Docs\Widgets\Filters\ReportsDashboard as Reports;

final class ReportsDashboard extends Reports
{
    // #region widgets/dashboards/filters-in-modal
    public function hasFiltersInModal(): bool
    {
        return true;
    }

    public function shouldPersistFilters(): bool
    {
        return true;
    }
    // #endregion widgets/dashboards/filters-in-modal
}
