<?php

declare(strict_types=1);

namespace Halogen\Settings;

use Halogen\Action\Input;
use Spatie\LaravelSettings\Settings;

final class CheckSettingsGroup extends Settings implements Input
{
    public string $name = 'Checked';

    public static function group(): string
    {
        return 'check';
    }
}
