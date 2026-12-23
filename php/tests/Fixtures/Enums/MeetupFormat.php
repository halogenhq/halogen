<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Enums;

use Halogen\HasColor;
use Halogen\HasIcon;
use Halogen\HasLabel;
use Halogen\Schema\Color;
use Halogen\Schema\Icon;

enum MeetupFormat: string implements HasColor, HasIcon, HasLabel
{
    case InPerson = 'in-person';
    case Online = 'online';

    public function label(): string
    {
        return $this === self::InPerson ? 'At a venue' : 'On a call';
    }

    public function icon(): Icon
    {
        return $this === self::InPerson ? Icon::MapPin : Icon::Video;
    }

    public function color(): Color
    {
        return $this === self::InPerson ? Color::Success : Color::Info;
    }
}
