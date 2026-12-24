<?php

declare(strict_types=1);

namespace App\Enums;

// #region getting-started/tutorial-orders/3
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum OrderStatus: string
{
    case Pending = 'pending';
    case Processing = 'processing';
    case Shipped = 'shipped';
    case Delivered = 'delivered';
    case Cancelled = 'cancelled';

    /** Whether the order still waits for its shipment. */
    public function isOpen(): bool
    {
        return $this === self::Pending || $this === self::Processing;
    }

    /** @return array<string, string> What its badge reads, by value. */
    public static function labels(): array
    {
        return array_combine(array_column(self::cases(), 'value'), array_column(self::cases(), 'name'));
    }

    /** @return array<string, Color> The color of its badge, by value. */
    public static function colors(): array
    {
        return [
            self::Pending->value => Color::Warning,
            self::Processing->value => Color::Info,
            self::Shipped->value => Color::Primary,
            self::Delivered->value => Color::Success,
            self::Cancelled->value => Color::Danger,
        ];
    }

    /** @return array<string, Icon> */
    public static function icons(): array
    {
        return [
            self::Pending->value => Icon::Clock,
            self::Processing->value => Icon::Package,
            self::Shipped->value => Icon::Truck,
            self::Delivered->value => Icon::PackageCheck,
            self::Cancelled->value => Icon::CircleX,
        ];
    }
}
// #endregion getting-started/tutorial-orders/3
