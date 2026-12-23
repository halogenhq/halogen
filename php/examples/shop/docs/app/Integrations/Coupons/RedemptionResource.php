<?php

declare(strict_types=1);

namespace Docs\Integrations\Coupons;

use App\Models\Redemption;
use App\Models\Store;
use Halogen\Api\ApiAccess;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\ResourceWithoutPages;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Validation\Rule;

/** @extends ResourceWithoutPages<Redemption> */
final class RedemptionResource extends ResourceWithoutPages
{
    protected string $model = Redemption::class;

    protected ?string $input = IssuedRedemption::class;

    public function represent(Model $redemption): IssuedRedemption
    {
        return new IssuedRedemption($redemption->coupon_id, $redemption->customer_email);
    }

    public function tenantOwnershipRelationship(Columns $redemption): Relation
    {
        return $redemption->coupon;
    }

    public function api(Columns $redemption): ApiAccess
    {
        return ApiAccess::read()->create();
    }

    // #region integrations/http-api/related-keys
    public function __construct(private readonly CurrentTenant $store) {}

    public function rules(?Model $redemption): array
    {
        $store = $this->store->get();

        return [
            'coupon_id' => [Rule::exists('coupons', 'id')->where('store_id', $store instanceof Store ? $store->id : null)],
        ];
    }
    // #endregion integrations/http-api/related-keys
}
