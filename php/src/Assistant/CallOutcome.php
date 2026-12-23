<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Halogen\Schema\Proposal;
use Halogen\Schema\ToolOutput;

/**
 * What a call did: what the model reads, and what the user reads. One that waits for the user has no result yet.
 *
 * @internal
 */
final readonly class CallOutcome
{
    private function __construct(public ?CallResult $result = null, public ?ToolOutput $output = null, public string $error = '', public ?FrozenCall $frozen = null, public ?Proposal $proposal = null) {}

    public static function ran(CallResult $result, ToolOutput $output): self
    {
        return new self($result, $output);
    }

    /** @param string $error In the words that the user reads. */
    public static function failed(CallResult $result, string $error): self
    {
        return new self($result, error: $error);
    }

    public static function asks(FrozenCall $frozen, Proposal $proposal): self
    {
        return new self(frozen: $frozen, proposal: $proposal);
    }
}
