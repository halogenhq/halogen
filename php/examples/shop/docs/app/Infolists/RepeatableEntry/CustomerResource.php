<?php

declare(strict_types=1);

namespace Docs\Infolists\RepeatableEntry;

// #region infolists/repeatable-entry/addresses
use App\Admin\Items\Address;
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    protected string $model = Customer::class;

    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required(),
        ]);
    }

    public function infolist(Columns $customer): Infolist
    {
        return Infolist::make([
            RepeatableEntry::make($customer->addresses)
                ->schema(Address::class, fn (Columns $address): array => [
                    TextEntry::make($address->label),
                    TextEntry::make($address->street),
                ]),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name),
        ]);
    }
}
// #endregion infolists/repeatable-entry/addresses
