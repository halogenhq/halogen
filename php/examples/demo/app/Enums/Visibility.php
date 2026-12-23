<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum Visibility: string implements HasLabel
{
    use Labelled;

    case Public = 'public';
    case Members = 'members';
    case Private = 'private';

    /** @return array<string, string> The descriptions, by value. */
    public static function descriptions(): array
    {
        return [
            self::Public->value => __('Anyone on the website.'),
            self::Members->value => __('Readers who are signed in.'),
            self::Private->value => __('Only the staff.'),
        ];
    }
}
