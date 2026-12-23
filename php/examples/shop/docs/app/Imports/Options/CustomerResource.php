<?php

declare(strict_types=1);

namespace Docs\Imports\Options;

// #region resources/exports/imports-4
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Slider;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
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

    public function import(Columns $customer): Importer
    {
        return Importer::make([
            ImportColumn::make($customer->name)->requiredMapping(),
            ImportColumn::make($customer->email)->requiredMapping(),
            ImportColumn::make($customer->country)->requiredMapping(),
        ])
            ->resolveRecord($customer->email)
            ->fillOnCreateUsing(
                $customer->discount,
                fn (CustomerImportOptions $options): int => $options->discount,
            )
            ->options(CustomerImportOptions::class, fn (Columns $options): array => [
                Slider::make($options->discount)
                    ->maxValue(30)
                    ->step(5)
                    ->helperText('Percent off every order of the customers that the file adds.'),
            ]);
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->country)->required()->maxLength(100),
            Slider::make($customer->discount)->maxValue(30)->step(5),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->searchable(),
        ]);
    }
}
// #endregion resources/exports/imports-4
