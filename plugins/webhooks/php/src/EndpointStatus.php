<?php

declare(strict_types=1);

namespace Halogen\Webhooks;

use Halogen\Schema\Color;

/** Whether a webhook is sent to. */
enum EndpointStatus: string
{
    case On = 'on';
    case Off = 'off';
    /** Off since its deliveries kept failing. */
    case Failing = 'failing';

    /** @return array<string, string> */
    public static function labels(): array
    {
        return [self::On->value => __('On'), self::Off->value => __('Off'), self::Failing->value => __('Off after failures')];
    }

    /** @return array<string, Color> */
    public static function colors(): array
    {
        return [self::On->value => Color::Success, self::Off->value => Color::Gray, self::Failing->value => Color::Danger];
    }
}
