<?php

declare(strict_types=1);

namespace Docs\Relations\Header;

use App\Admin\RelationManagers;
use App\Models\Customer;
use Halogen\Action\CreateAction;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;

final class CustomerOrders extends RelationManagers\CustomerOrders
{
    // #region resources/managing-relationships/owner-actions
    public function headerActions(Columns $order): array
    {
        return [
            CreateAction::make(),
            CancelOpenOrders::class,
            UrlAction::make('Write to the customer')
                ->urlUsing(fn (Customer $customer): string => "mailto:{$customer->email}"),
        ];
    }
    // #endregion resources/managing-relationships/owner-actions
}
