<?php

declare(strict_types=1);

namespace App\Enums;

enum Amenity: string
{
    case Wifi = 'wifi';
    case StepFreeAccess = 'step_free_access';
    case Projector = 'projector';
    case Parking = 'parking';
}
