<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Ai\Grant;
use Halogen\Ai\Program;
use Halogen\Ai\Tools\Toolbox;
use Halogen\PanelDefinition;
use Halogen\Schema\AiScope;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;

/**
 * What the assistant and its screens reach the panel's records through: the tools of its AI clients, as the signed-in user.
 *
 * @internal
 */
final readonly class Toolboxes
{
    public function __construct(private Container $container, private PanelDefinition $panel) {}

    public function of(?Authenticatable $user): Toolbox
    {
        abort_unless($user instanceof Model, 404);
        $key = $user->getAuthIdentifier();
        $program = new Program($user, Grant::make(...AiScope::cases()), 'assistant:'.(is_scalar($key) ? $key : ''), '', '');

        return new Toolbox($this->container, $program, $this->panel->assistant->actions ?? []);
    }
}
