<?php

declare(strict_types=1);

namespace Docs\Integrations;

use App\Models\Customer;
use Halogen\Ai\AiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    protected string $model = Customer::class;

    public function form(Columns $customer): Form
    {
        return Form::make([TextInput::make($customer->name)->required()]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([TextColumn::make($customer->name)]);
    }

    // #region integrations/resource-access/closed
    public function ai(Columns $customer): AiAccess
    {
        return AiAccess::none();
    }
    // #endregion integrations/resource-access/closed
}
