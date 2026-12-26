<?php

declare(strict_types=1);

namespace Halogen\Http;

use Halogen\PanelDefinition;
use Illuminate\Auth\Access\Response;
use Illuminate\Container\Attributes\Scoped;
use Illuminate\Contracts\Auth\Authenticatable;

/**
 * Whom the panel lets in. An ability that no one defined lets in nobody.
 *
 * @internal
 */
#[Scoped]
final readonly class PanelAccess
{
    public function __construct(private PanelDefinition $panel, private Answers $answers) {}

    public function inspect(Authenticatable $user): Response
    {
        return $this->answers->inspect($this->panel->access, user: $user, panel: $this->panel);
    }

    public function admits(?Authenticatable $user): bool
    {
        return $user !== null && $this->inspect($user)->allowed();
    }
}
