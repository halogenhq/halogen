<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Closure;

/** What the fake AI provider answers to one step of the assistant: its words, its calls, or its failure. */
final class Reply
{
    /** @internal */
    public private(set) int $input = 0;

    /** @internal */
    public private(set) int $output = 0;

    /** @internal */
    public private(set) ?Closure $during = null;

    /** @param list<array{string, array<string, mixed>|Closure(array<string, mixed>): array<string, mixed>}> $calls */
    private function __construct(
        /** @internal */
        public readonly string $text = '',
        /** @internal */
        public readonly array $calls = [],
        /** @internal */
        public readonly ?int $status = null,
    ) {}

    /** Words, which end the answer. */
    public static function text(string $text): self
    {
        return new self($text);
    }

    /**
     * A call of a tool, such as `run-action`.
     *
     * @param  array<string, mixed>|Closure(array<string, mixed>): array<string, mixed>  $input  Or what makes it of the last call's result, such as of the version that `get-record` read.
     */
    public static function call(string $tool, array|Closure $input = []): self
    {
        return new self(calls: [[$tool, $input]]);
    }

    /**
     * Another call in the same step.
     *
     * @param  array<string, mixed>|Closure(array<string, mixed>): array<string, mixed>  $input
     */
    public function andCall(string $tool, array|Closure $input = []): self
    {
        $with = new self($this->text, [...$this->calls, [$tool, $input]], $this->status);
        [$with->input, $with->output, $with->during] = [$this->input, $this->output, $this->during];

        return $with;
    }

    /** A failure of the provider, with the status that it answers: 413 is a request that it finds too large. */
    public static function failure(int $status = 500): self
    {
        return new self(status: $status);
    }

    /** The tokens that the step read and wrote, for the budget. */
    public function usage(int $input, int $output): self
    {
        [$this->input, $this->output] = [$input, $output];

        return $this;
    }

    /** Runs code once the step's words are out and before it ends, such as the user's stop. */
    public function during(Closure $during): self
    {
        $this->during = $during;

        return $this;
    }
}
