<?php

declare(strict_types=1);

namespace Halogen\Settings\Tests;

use Halogen\Action\Input;
use Halogen\Settings\PerTenant;
use Spatie\LaravelSettings\Attributes\ShouldBeEncrypted;
use Spatie\LaravelSettings\Settings;

final class StoreSettings extends Settings implements Input
{
    use PerTenant;

    public string $theme = 'light';

    #[ShouldBeEncrypted]
    public ?string $token = null;

    protected static function name(): string
    {
        return 'store';
    }
}
