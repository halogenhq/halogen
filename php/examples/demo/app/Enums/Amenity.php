<?php

declare(strict_types=1);

namespace App\Enums;

use Halogen\HasIcon;
use Halogen\HasLabel;
use Halogen\Schema\Icon;

enum Amenity: string implements HasIcon, HasLabel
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

    public function icon(): Icon
    {
        return match ($this) {
            self::Wifi => Icon::Wifi,
            self::StepFreeAccess => Icon::PersonWheelchair,
            self::Projector => Icon::Projector,
            self::Parking => Icon::Car,
        };
    }
}
