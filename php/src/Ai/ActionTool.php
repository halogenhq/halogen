<?php

declare(strict_types=1);

namespace Halogen\Ai;

use Closure;

/** How an AI client runs an action: what it does, in words, and an input that is simpler than its modal's. */
final class ActionTool
{
    /** @internal */
    public private(set) ?string $description = null;

    /** @internal */
    public private(set) ?Closure $input = null;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** What the action does, and when to run it. */
    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    /**
     * What a client sends in place of the modal's fields. The closure takes the `Input` that it declares, and answers with
     * the modal's values by field, whose rules check them.
     */
    public function input(Closure $values): self
    {
        ProgramAccess::inputOf($values);
        $this->input = $values;

        return $this;
    }
}
