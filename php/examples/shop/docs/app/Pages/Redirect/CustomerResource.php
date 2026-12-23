<?php

declare(strict_types=1);

namespace Docs\Pages\Redirect;

use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RedirectPage;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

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
            TextInput::make($customer->country)->required()->maxLength(100),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->searchable(),
        ]);
    }

    // #region resources/pages/create-page-1
    public function createPageRedirect(Model $customer): RedirectPage
    {
        return RedirectPage::Index;
    }
    // #endregion resources/pages/create-page-1

    // #region resources/pages/edit-page-1
    public function editPageRedirect(Model $customer): RedirectPage
    {
        return RedirectPage::Index;
    }
    // #endregion resources/pages/edit-page-1
}
