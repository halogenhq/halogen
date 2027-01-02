<?php

declare(strict_types=1);

namespace Docs\Actions;

use App\Admin\Widgets\OrdersByStatus;
use Halogen\Action\UrlAction;
use Halogen\Dashboard;
use Halogen\Schema\Icon;

final class PackingDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    // #region actions/placing-actions/page-link
    public function headerActions(): array
    {
        return [
            UrlAction::make('Packing guide')
                ->icon(Icon::BookOpen)
                ->url('https://example.com/packing')
                ->openUrlInNewTab(),
        ];
    }
    // #endregion actions/placing-actions/page-link

    public function widgets(): array
    {
        return [OrdersByStatus::class];
    }
}
