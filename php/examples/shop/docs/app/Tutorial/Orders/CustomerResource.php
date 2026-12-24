<?php

declare(strict_types=1);

namespace Docs\Tutorial\Orders;

use App\Models\Customer;
use Docs\Tutorial\Customers\CustomerResource as Contacts;
use Halogen\Eloquent\Columns;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

class CustomerResource extends Contacts
{
    /** @param Columns<Customer> $customer */
    // #region getting-started/tutorial-orders/8
    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->description($customer->email)->sortable()->searchable(),
            TextColumn::make($customer->country)->sortable(),
            TextColumn::count($customer->orders)->label('Orders')->sortable(),
            TextColumn::make($customer->created_at)->label('Customer since')->date()->sortable(),
        ]);
    }
    // #endregion getting-started/tutorial-orders/8
}
