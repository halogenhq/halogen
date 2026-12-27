<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Halogen\Action\Action;
use Halogen\Action\BoundAction;
use Halogen\Action\ResourceAction;
use Halogen\Eloquent\Column;
use Illuminate\Database\Eloquent\Model;

/** What a resource opens to AI, the panel's assistant and the clients of its MCP server. */
final class AiAccess extends ProgramAccess
{
    /**
     * @internal
     *
     * @var array<class-string, ActionTool>
     */
    public private(set) array $actionTools = [];

    /**
     * @internal
     *
     * Whether the resource says nothing of AI, which `ResourceAdditions::openToAi()` opens to reads.
     */
    public private(set) bool $isUndeclared = false;

    /**
     * @internal
     *
     * @var list<Column<Model, mixed>>|null
     */
    public private(set) ?array $discussionFields = null;

    /** @internal */
    public static function undeclared(): self
    {
        $access = self::none();
        $access->isUndeclared = true;

        return $access;
    }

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

    /**
     * Lets whoever posts in a record's discussion ask the assistant in it. Everyone who can open the record reads the
     * answer, so the assistant reads the messages and these columns alone: name only what all of them may read.
     *
     * @param  list<Column<Model, mixed>>  $columns
     */
    public function discussionFields(array $columns): self
    {
        $this->discussionFields = $columns;

        return $this;
    }

    /** @internal */
    public function toolOf(BoundAction $action): ?ActionTool
    {
        return $action->handler === null ? null : $this->actionTools[$action->handler::class] ?? null;
    }
}
