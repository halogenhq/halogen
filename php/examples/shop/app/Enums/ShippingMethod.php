<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\Schema\Icon;

enum ShippingMethod: string
{
    case Standard = 'standard';
    case Express = 'express';
    case Pickup = 'pickup';

    /** @return array<string, string> What each method means for the customer, by value. */
    public static function descriptions(): array
    {
        return [
            self::Standard->value => '3 to 5 business days.',
            self::Express->value => 'The next business day, for orders placed by 2 pm.',
            self::Pickup->value => "The customer collects it from the shop's counter.",
        ];
    }

    /** @return array<string, Icon> */
    public static function icons(): array
    {
        return [
            self::Standard->value => Icon::Truck,
            self::Express->value => Icon::Zap,
            self::Pickup->value => Icon::Store,
        ];
    }
}
