<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Closure;

/**
 * The user's yes to a call. A tool asks for it past the gates of its resource, so that a call that they refuse doesn't use
 * it up.
 *
 * @internal
 */
final readonly class Approval
{
    /** @param Closure(): bool $given */
    private function __construct(private Closure $given, public bool $ofEveryWrite) {}

    /**
     * Asks before what can't be undone alone, as an MCP client does.
     *
     * @param  Closure(): bool  $given
     */
    public static function ofDestroying(Closure $given): self
    {
        return new self($given, false);
    }

    /** Asks before each write, and shows the user what it would change and how to take it back, as the assistant does. */
    public static function ofEveryWrite(bool $isGiven): self
    {
        return new self(fn (): bool => $isGiven, true);
    }

    public function isMissing(bool $destroys = false): bool
    {
        return ($this->ofEveryWrite || $destroys) && ! ($this->given)();
    }
}
