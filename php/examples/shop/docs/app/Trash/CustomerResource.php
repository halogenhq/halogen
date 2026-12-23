<?php

declare(strict_types=1);

namespace Docs\Trash;

// #region resources/soft-deletes/3
use Docs\Models\Customer;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\DeleteBulkAction;
use Halogen\Action\EditAction;
use Halogen\Action\ForceDeleteAction;
use Halogen\Action\ForceDeleteBulkAction;
use Halogen\Action\RestoreAction;
use Halogen\Action\RestoreBulkAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Halogen\Table\TrashedFilter;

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
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->description($customer->email)->searchable(),
        ])
            ->filters([TrashedFilter::make()->label('Deleted customers')])
            // #region resources/listing-records/restore
            ->recordActions([
                ActionGroup::make([
                    EditAction::make(),
                    DeleteAction::make(),
                    RestoreAction::make(),
                    ForceDeleteAction::make(),
                ]),
            ])
            ->toolbarActions([
                DeleteBulkAction::make(),
                RestoreBulkAction::make(),
                ForceDeleteBulkAction::make(),
            ]);
        // #endregion resources/listing-records/restore
    }
}
// #endregion resources/soft-deletes/3
