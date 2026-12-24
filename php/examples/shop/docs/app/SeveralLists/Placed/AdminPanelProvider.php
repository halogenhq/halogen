<?php

declare(strict_types=1);

namespace Docs\SeveralLists\Placed;

use Docs\SeveralLists\FlagForAdmin;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Resource;
use Halogen\ResourceAdditions;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            // #region resources/listing-records/placements
            ->databaseNotifications()
            ->resourcesUsing(fn (Resource $resource, ResourceAdditions $additions) => $additions
                ->addHeaderActions([RequestReview::class])
                ->addRecordHeaderActions([FlagForAdmin::class])
                ->addBulkActions([FlagSelection::class]));
        // #endregion resources/listing-records/placements
    }
}
