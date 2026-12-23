<?php

declare(strict_types=1);

namespace Halogen;

use Illuminate\Support\Facades\Context;

/** Which panel the code runs in, and in a queued job the panel of the request that dispatched it. */
final class CurrentPanel
{
    /** @internal */
    public const string CONTEXT = 'halogen.panel';

    /** Null outside every panel, such as in a command. */
    public static function id(): ?string
    {
        return app()->bound(PanelDefinition::class) ? app(PanelDefinition::class)->id : null;
    }

    public static function is(string $id): bool
    {
        return self::id() === $id;
    }

    /** @internal The jobs that the request dispatches carry it. */
    public static function carry(?string $id): void
    {
        $id === null ? Context::forgetHidden(self::CONTEXT) : Context::addHidden(self::CONTEXT, $id);
    }
}
