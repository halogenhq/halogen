<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;

enum DeliveryStatus: string implements HasColor, HasLabel
{
    /** It waits for its first try, or for the next one. */
    case Pending = 'pending';
    case Delivered = 'delivered';
    /** Its last try failed. */
    case Failed = 'failed';

    public function label(): string
    {
        return match ($this) {
            self::Pending => __('Pending'),
            self::Delivered => __('Delivered'),
            self::Failed => __('Failed'),
        };
    }

    public function color(): Color
    {
        return match ($this) {
            self::Pending => Color::Info,
            self::Delivered => Color::Success,
            self::Failed => Color::Danger,
        };
    }
}
