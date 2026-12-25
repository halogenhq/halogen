<?php

declare(strict_types=1);

namespace Docs\Hooks;

// #region resources/lifecycle-hooks/1
use App\Enums\OrderStatus;
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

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
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->sortable()->searchable(),
        ]);
    }

    #[\Override]
    public function beforeDelete(Model $customer): void
    {
        $open = $customer->orders()->whereIn('status', [OrderStatus::Pending, OrderStatus::Processing])->count();
        if ($open > 0) {
            throw new ConflictHttpException("{$customer->name} has {$open} orders to ship. Ship or cancel them first.");
        }
    }
}
// #endregion resources/lifecycle-hooks/1
