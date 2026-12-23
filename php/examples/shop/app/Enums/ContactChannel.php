<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;
use Halogen\Schema\Icon;

enum ContactChannel: string implements HasLabel
{
    case Email = 'email';
    case Sms = 'sms';
    case Phone = 'phone';

    public function label(): string
    {
        return match ($this) {
            self::Email => 'Email',
            self::Sms => 'SMS',
            self::Phone => 'Phone',
        };
    }

    /** @return array<string, Icon> */
    public static function icons(): array
    {
        return [
            self::Email->value => Icon::Mail,
            self::Sms->value => Icon::MessageSquare,
            self::Phone->value => Icon::Phone,
        ];
    }

    /** @return array<string, string> */
    public static function labels(): array
    {
        return array_column(array_map(fn (self $channel): array => [$channel->value, $channel->label()], self::cases()), 1, 0);
    }
}
