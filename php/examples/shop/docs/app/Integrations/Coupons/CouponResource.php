<?php

declare(strict_types=1);

namespace Docs\Integrations\Coupons;

// #region integrations/http-api/10
use App\Models\Coupon;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\ResourceWithoutPages;
use Illuminate\Database\Eloquent\Model;

/** @extends ResourceWithoutPages<Coupon> */
final class CouponResource extends ResourceWithoutPages
{
    protected string $model = Coupon::class;

    protected ?string $input = IssuedCoupon::class;

    public function represent(Model $coupon): CouponCode
    {
        return new CouponCode($coupon->code, $coupon->percent_off);
    }

    public function rules(?Model $coupon): array
    {
        return [
            'code' => ['max:20'],
            'percent_off' => ['between:1,90'],
        ];
    }

    public function tenantOwnershipRelationship(Columns $coupon): Relation
    {
        return $coupon->store;
    }

    public function api(Columns $coupon): ApiAccess
    {
        return ApiAccess::read()->create()->update();
    }
}
// #endregion integrations/http-api/10
