<?php

declare(strict_types=1);

namespace Halogen\Schema;

enum ContainerSize: string
{
    case Xs = 'xs';
    case Sm = 'sm';
    case Md = 'md';
    case Lg = 'lg';
    case Xl = 'xl';
    case TwoXl = '2xl';
    case ThreeXl = '3xl';
    case FourXl = '4xl';
    case FiveXl = '5xl';
    case SixXl = '6xl';
    case SevenXl = '7xl';
}
