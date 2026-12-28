<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\Schema\Icon;

enum Newsletter: string
{
    case NewArrivals = 'new_arrivals';
    case Offers = 'offers';
    case BackInStock = 'back_in_stock';

    // #region resources/enums/descriptions
    /** @return array<string, string> What each newsletter holds, by value. */
    public static function descriptions(): array
    {
        return [
            self::NewArrivals->value => 'The products added to the catalog each week.',
            self::Offers->value => 'Sales and coupons, a few times a month.',
            self::BackInStock->value => 'A product the customer looked at is in stock again.',
        ];
    }
    // #endregion resources/enums/descriptions

    /** @return array<string, Icon> */
    public static function icons(): array
    {
        return [
            self::NewArrivals->value => Icon::Sparkles,
            self::Offers->value => Icon::BadgePercent,
            self::BackInStock->value => Icon::PackageCheck,
        ];
    }
}
