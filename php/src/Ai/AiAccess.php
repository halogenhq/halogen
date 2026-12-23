<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Action\Action;
use Halogen\Action\BoundAction;
use Halogen\Action\ResourceAction;

/** What a resource opens to AI clients, through the panel's MCP server. */
final class AiAccess extends ProgramAccess
{
    /**
     * @internal
     *
     * @var array<class-string, ActionTool>
     */
    public private(set) array $actionTools = [];

    /**
     * Opens an action, as `action()` does, with a tool that says what it does or takes an input of its own.
     *
     * @param  class-string<Action<*, *>|ResourceAction<*, *>>  $action
     */
    public function actionTool(string $action, ActionTool $tool): self
    {
        $this->actionTools[$action] = $tool;

        return $this->action($action);
    }

    /** @internal */
    public function toolOf(BoundAction $action): ?ActionTool
    {
        return $action->handler === null ? null : $this->actionTools[$action->handler::class] ?? null;
    }
}
