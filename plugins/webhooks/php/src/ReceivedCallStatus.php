<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\HasColor;
use Halogen\HasLabel;
use Halogen\Schema\Color;

enum ReceivedCallStatus: string implements HasColor, HasLabel
{
    case Received = 'received';
    /** Its job couldn't be queued, or said that it failed. */
    case Failed = 'failed';

    public function label(): string
    {
        return match ($this) {
            self::Received => __('Received'),
            self::Failed => __('Failed'),
        };
    }

    public function color(): Color
    {
        return match ($this) {
            self::Received => Color::Success,
            self::Failed => Color::Danger,
        };
    }
}
