<?php

declare(strict_types=1);

namespace App\Admin;

use App\Enums\Newsletter;
use App\Enums\OrderStatus;
use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TableColumn;
use Halogen\Entries\TextEntry;
use Halogen\Form\CheckboxList;
use Halogen\Form\Form;
use Halogen\Form\Slider;
use Halogen\Form\TagsInput;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Alignment;
use Halogen\Schema\FontWeight;
use Halogen\Schema\Icon;
use Halogen\Schema\TextSize;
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

    public function infolist(Columns $customer): Infolist
    {
        return Infolist::make([
            TextEntry::make($customer->name)->hiddenLabel()->size(TextSize::Lg)->weight(FontWeight::Semibold)->columnSpanFull(),
            TextEntry::make($customer->email)->icon(Icon::Mail)->urlUsing(fn (Customer $customer): string => "mailto:{$customer->email}")->copyable(),
            TextEntry::make($customer->phone)->icon(Icon::Phone)->placeholder('No phone'),
            TextEntry::make($customer->country),
            TextEntry::make($customer->created_at)->label('Customer since')->date(),
            RepeatableEntry::relationship($customer->orders)
                ->label('Orders')
                ->placeholder('No orders yet')
                ->schema(Order::class, fn (Columns $order): array => [
                    TextEntry::make($order->number)->prefix('#'),
                    TextEntry::make($order->status)->badge()->labels(OrderStatus::labels())->colors(OrderStatus::colors()),
                    TextEntry::make($order->total)->money('USD'),
                    TextEntry::make($order->placed_at)->date(),
                ])
                ->table([
                    TableColumn::make('Order'),
                    TableColumn::make('Status'),
                    TableColumn::make('Total')->alignment(Alignment::End)->width('8rem'),
                    TableColumn::make('Placed'),
                ])
                ->columnSpanFull(),
        ])->columns(2);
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
