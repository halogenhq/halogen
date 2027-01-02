<?php

declare(strict_types=1);

namespace Docs\CustomPages\Value;

use App\Admin\Widgets\OrdersByStatus;
use Halogen\Action\UrlAction;
use Halogen\Dashboard;

final class SalesDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    // #region panels/custom-pages/value-link
    public function headerActions(): array
    {
        return [
            UrlAction::make("This year's sales")
                ->urlUsing(fn (): string => SalesYearPage::url(['year' => now()->year])),
        ];
    }
    // #endregion panels/custom-pages/value-link

    public function widgets(): array
    {
        return [OrdersByStatus::class];
    }
}
