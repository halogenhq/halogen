<?php

declare(strict_types=1);

namespace Halogen\Translatable;

use Halogen\Panel;
use Halogen\Plugin;

/** The translations that the application's models keep with Spatie's laravel-translatable. */
final class Translatable implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'translatable';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->translationDriver(TranslatableDriver::class);
    }
}
