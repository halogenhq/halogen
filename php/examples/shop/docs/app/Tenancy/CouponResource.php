<?php

declare(strict_types=1);

namespace Docs\Tenancy;

// #region users-and-access/tenancy/ownership-2
use App\Models\Coupon;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Coupon> */
final class CouponResource extends Resource
{
    protected string $model = Coupon::class;

    public function recordTitle(Columns $coupon): Column
    {
        return $coupon->code;
    }

    public function form(Columns $coupon): Form
    {
        return Form::make([
            TextInput::make($coupon->code)->required()->maxLength(32)->unique(),
            TextInput::make($coupon->percent_off)->integer()->required()->minValue(1)->maxValue(100),
        ]);
    }

    public function table(Columns $coupon): Table
    {
        return Table::make([
            TextColumn::make($coupon->code)->searchable(),
            TextColumn::make($coupon->percent_off)->suffix('%'),
        ]);
    }

    public function tenantOwnershipRelationship(Columns $coupon): Relation
    {
        return $coupon->store;
    }
}
// #endregion users-and-access/tenancy/ownership-2
