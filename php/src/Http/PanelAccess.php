<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;

/**
 * Whom the panel lets in. An ability that no one defined lets in nobody.
 *
 * @internal
 */
final readonly class PanelAccess
{
    public function __construct(private PanelDefinition $panel, private Gate $gate) {}

    public function inspect(Authenticatable $user): Response
    {
        return $this->gate->forUser($user)->inspect($this->panel->access);
    }

    public function admits(?Authenticatable $user): bool
    {
        return $user !== null && $this->inspect($user)->allowed();
    }
}
