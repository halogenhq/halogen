<?php

declare(strict_types=1);

namespace Docs\SeveralLists;

// #region resources/pages/6
use Halogen\ActivityLog\ActivityLogEntry;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Database\Eloquent\Model;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('view-panel')
            ->databaseNotifications()
            ->activityLog()
            ->resourcesUsing(function (Resource $resource, ResourceAdditions $additions): void {
                // An order's items list under their order, which is what an admin looks at.
                if ($resource->parentResource() !== null) {
                    return;
                }
                $additions->addRecordActions([FlagForAdmin::class]);
                if ($resource->slug() === 'customers') {
                    $additions->addColumns([
                        TextColumn::loaded('changes', self::changes(...))
                            ->label('Changes')
                            ->placeholder('0')
                            ->toggleableHiddenByDefault(),
                    ]);
                }
            });
    }

    /**
     * How many changes the activity log holds for each listed customer.
     *
     * @param  Collection<int, Model>  $customers
     * @return array<int>
     */
    private static function changes(Collection $customers): array
    {
        return ActivityLogEntry::query()
            ->where('resource', 'customers')
            ->whereIn('record_key', $customers->modelKeys())
            ->pluck('record_key')
            ->countBy()
            ->all();
    }
}
// #endregion resources/pages/6
