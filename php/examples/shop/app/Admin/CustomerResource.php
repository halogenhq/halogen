<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\Newsletter;
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
use Halogen\Form\Slider;
use Halogen\Form\TagsInput;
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
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->phone)->tel()->nullable()->maxLength(32),
            TextInput::make($customer->country)->required()->maxLength(100),
            Slider::make($customer->discount)->maxValue(30)->step(5)->helperText('Percent off every order the customer places.'),
            CheckboxList::enum($customer->newsletters)->descriptions(Newsletter::descriptions())->columns(2)->bulkToggleable(),
            TagsInput::make($customer->tags)
                ->nullable()
                ->suggestions('wholesale', 'vip', 'press')
                ->tagRules('alpha_dash', 'max:20')
                ->maxItems(5),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->sortable()->searchable(),
            TextColumn::make($customer->email)->searchable()->toggleable(),
            TextColumn::make($customer->country)->sortable(),
            TextColumn::make($customer->created_at)->label('Customer since')->date()->sortable(),
        ]);
    }
}
