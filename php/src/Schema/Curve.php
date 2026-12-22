<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum Curve: string
{
    case Linear = 'linear';
    case Smooth = 'smooth';
    case Step = 'step';
}
