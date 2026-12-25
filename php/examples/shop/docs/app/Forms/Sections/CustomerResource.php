<?php

declare(strict_types=1);

namespace Docs\Forms\Sections;

// #region forms/sections/1
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Icon;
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
            Section::make('Contact')
                ->description('Where the shop reaches the customer about an order.')
                ->icon(Icon::Mail)
                ->columns(2)
                ->schema([
                    TextInput::make($customer->email)->email()->required(),
                    TextInput::make($customer->phone)->tel()->nullable(),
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
// #endregion forms/sections/1
