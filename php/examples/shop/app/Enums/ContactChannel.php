<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasIcon;
use Halogen\HasLabel;
use Halogen\Schema\Icon;

enum ContactChannel: string implements HasIcon, HasLabel
{
    case Email = 'email';
    case Sms = 'sms';
    case Phone = 'phone';

    // #region resources/enums/labels
    public function label(): string
    {
        return match ($this) {
            self::Email => 'Email',
            self::Sms => 'SMS',
            self::Phone => 'Phone',
        };
    }
    // #endregion resources/enums/labels

    public function icon(): Icon
    {
        return match ($this) {
            self::Email => Icon::Mail,
            self::Sms => Icon::MessageSquare,
            self::Phone => Icon::Phone,
        };
    }

    /** @return array<string, Icon> */
    public static function icons(): array
    {
        return array_combine(array_column(self::cases(), 'value'), array_map(fn (self $channel): Icon => $channel->icon(), self::cases()));
    }
}
