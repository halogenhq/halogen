<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum Level: string implements HasLabel
{
    use Labelled {
        label as private named;
    }

    case Open = 'open';
    case Beginner = 'beginner';
    case Intermediate = 'intermediate';
    case Advanced = 'advanced';
    case Masterclass = 'masterclass';

    public function label(): string
    {
        return match ($this) {
            self::Open => __('Open to all'),
            default => $this->named(),
        };
    }
}
