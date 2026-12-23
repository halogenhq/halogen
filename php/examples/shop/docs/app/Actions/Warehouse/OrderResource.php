<?php

declare(strict_types=1);

namespace Docs\Actions\Warehouse;

// #region actions/placing-actions/6
use App\Admin\Actions\MarkAsShipped;
use App\Admin\OrderResource as AdminOrderResource;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;

final class OrderResource extends AdminOrderResource
{
    public function table(Columns $order): Table
    {
        return parent::table($order)->recordActions([MarkAsShipped::class, EditAction::make()]);
    }

    public function editHeaderActions(Columns $order): array
    {
        return [ViewAction::make()];
    }
}
// #endregion actions/placing-actions/6
