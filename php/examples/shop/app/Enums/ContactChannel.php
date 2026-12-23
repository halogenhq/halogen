<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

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
}
