<?php

declare(strict_types=1);

namespace Docs\Enums;

// #region resources/enums/1
use Halogen\HasColor;
use Halogen\HasIcon;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum OrderStatus: string implements HasColor, HasIcon
{
    case Pending = 'pending';
    case Processing = 'processing';
    case Shipped = 'shipped';
    case Delivered = 'delivered';
    case Cancelled = 'cancelled';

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

    public function icon(): Icon
    {
        return match ($this) {
            self::Pending => Icon::Clock,
            self::Processing => Icon::Package,
            self::Shipped => Icon::Truck,
            self::Delivered => Icon::PackageCheck,
            self::Cancelled => Icon::CircleX,
        };
    }
}
// #endregion resources/enums/1
