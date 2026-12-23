<?php

declare(strict_types=1);

namespace Docs\Tenancy;

// #region users-and-access/tenancy/ownership-parent
use App\Models\Redemption;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Redemption> */
final class RedemptionResource extends Resource
{
    protected string $model = Redemption::class;

    public function recordTitle(Columns $redemption): Column
    {
        return $redemption->customer_email;
    }

    public function form(Columns $redemption): Form
    {
        return Form::make([
            Select::relationship($redemption->coupon->code)->required(),
            TextInput::make($redemption->customer_email)->email()->required(),
        ]);
    }

    public function table(Columns $redemption): Table
    {
        return Table::make([
            TextColumn::make($redemption->customer_email),
        ]);
    }

    public function tenantOwnershipRelationship(Columns $redemption): Relation
    {
        return $redemption->coupon;
    }
}
// #endregion users-and-access/tenancy/ownership-parent
