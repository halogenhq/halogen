<?php

declare(strict_types=1);

namespace Docs\Imports;

use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Imports\ImportColumn;
use Halogen\Imports\Importer;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
class CustomerResource extends Resource
{
    protected string $model = Customer::class;

    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    // #region resources/exports/imports-1
    public function import(Columns $customer): Importer
    {
        return Importer::make([
            ImportColumn::make($customer->name)
                ->requiredMapping()
                ->example('Olivia Martin'),
            ImportColumn::make($customer->email)
                ->requiredMapping()
                ->guess('E-mail', 'Email address')
                ->example('olivia@example.com'),
            ImportColumn::make($customer->phone)
                ->sensitive()
                ->ignoreBlankState(),
            ImportColumn::make($customer->country)
                ->requiredMapping()
                ->example('Canada'),
        ])->resolveRecord($customer->email);
    }
    // #endregion resources/exports/imports-1

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->phone)->tel()->nullable(),
            TextInput::make($customer->country)->required()->maxLength(100),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->searchable(),
            TextColumn::make($customer->email),
        ]);
    }
}
