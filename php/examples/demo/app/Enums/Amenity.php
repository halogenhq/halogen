<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasLabel;

enum Amenity: string implements HasLabel
{
    use Labelled {
        label as private named;
    }

    case Wifi = 'wifi';
    case StepFreeAccess = 'step_free_access';
    case Projector = 'projector';
    case Parking = 'parking';

    public function label(): string
    {
        return match ($this) {
            self::Wifi => __('Wi-Fi'),
            self::StepFreeAccess => __('Step-free access'),
            default => $this->named(),
        };
    }
}
