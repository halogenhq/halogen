<?php

declare(strict_types=1);

namespace Docs\Pages\Confirmed;

use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Notification;
use Halogen\Resource;
use Halogen\Schema\Status;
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

    // #region resources/creating-records/welcome
    public static function welcome(string $name): Notification
    {
        return Notification::make('Customer created')->status(Status::Success)->body($name);
    }
    // #endregion resources/creating-records/welcome

    // #region resources/creating-records/notification
    #[\Override]
    public function createdNotification(Model $customer, Notification $notification): Notification
    {
        return self::welcome($customer->name);
    }
    // #endregion resources/creating-records/notification
}
