<?php

declare(strict_types=1);

namespace Halogen\Ai\Tools;

use Halogen\Records\ShownRun;

/**
 * What a tool answers: a value as JSON with what it is about in words, or a question for the user while nothing ran.
 *
 * @internal
 */
final readonly class ToolReply
{
    /** @param string|null $run The ID of a run that goes on in the queue. */
    private function __construct(public string $about, public mixed $value, public ?string $run = null, public string $label = '', public ?Proposal $proposal = null, public ?ShownRun $shown = null) {}

    /** @param array<string, mixed> $value */
    public static function of(string $about, array $value, ?string $run = null, string $label = '', ?ShownRun $shown = null): self
    {
        return new self($about, $value, $run, $label, shown: $shown);
    }

    public static function asks(Proposal $proposal): self
    {
        return new self('', null, proposal: $proposal);
    }
}
