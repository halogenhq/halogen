<?php

declare(strict_types=1);

namespace App\Enums;

// #region getting-started/tutorial-orders/3
use Halogen\HasColor;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum OrderStatus: string implements HasColor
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

    public function color(): Color
    {
        return match ($this) {
            self::Pending => Color::Warning,
            self::Processing => Color::Info,
            self::Shipped => Color::Primary,
            self::Delivered => Color::Success,
            self::Cancelled => Color::Danger,
        };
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
