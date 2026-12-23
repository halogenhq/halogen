<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum Audience: string implements HasLabel
{
    use Labelled;

    case Beginners = 'beginners';
    case Experts = 'experts';
    case Students = 'students';
    case Teams = 'teams';

    /** @return array<string, string> The descriptions, by value. */
    public static function descriptions(): array
    {
        return [
            self::Beginners->value => __("New to the meetup's stack."),
            self::Experts->value => __('Shipping it in production.'),
            self::Students->value => __('At university or a bootcamp.'),
            self::Teams->value => __('Companies that send a group.'),
        ];
    }
}
