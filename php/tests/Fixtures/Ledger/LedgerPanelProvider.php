<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Ledger;

use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\Tests\Fixtures\Admin\PlainRenderer;

final class LedgerPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('ledger')->renderer(PlainRenderer::class)->accessFor('open-admin')
            ->resources([PostResource::class, StaffResource::class, NoteResource::class])->pages([SettingsPage::class])
            ->activityLog()->activityLogPageFor('see-stock')->activityLogExportFor('export-ledger')->activityLogRetention(30);
    }
}
