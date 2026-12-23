<?php

declare(strict_types=1);

use App\Models\Customer;
use Halogen\Action\UrlAction;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Schema\Icon;

$customer = new Columns(Customer::class);

return [
    'actions/placing-actions/url-actions-2' => Infolist::make([
        // #region actions/placing-actions/url-actions-2
        TextEntry::make($customer->email)->suffixAction(
            UrlAction::make('Email')->icon(Icon::Mail)->urlUsing(fn (Customer $customer): string => "mailto:{$customer->email}"),
        ),
        // #endregion actions/placing-actions/url-actions-2
    ]),
];
