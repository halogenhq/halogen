<?php

declare(strict_types=1);

namespace Halogen\Assistant;

/**
 * What a step of the model took, as its provider counts it or by what went over the wire.
 *
 * @internal
 */
final class StepTokens
{
    public private(set) bool $isAnswered = false;

    private int $written = 0;

    private int $input = 0;

    private int $output = 0;

    /** @param int $sent The bytes that the step sends. */
    public function __construct(private readonly int $sent) {}

    /** Whether this is the first sign of an answer. */
    public function answers(): bool
    {
        $isFirst = ! $this->isAnswered;
        $this->isAnswered = true;

        return $isFirst;
    }

    public function wrote(string $delta): void
    {
        $this->written += strlen($delta);
    }

    public function counted(int $input, int $output): void
    {
        [$this->input, $this->output] = [$input, $output];
    }

    /**
     * Of a step that was cut. A provider may count one at its end alone, and no token is shorter than a byte.
     *
     * @return array{int, int} The input and the output.
     */
    public function ofCut(): array
    {
        return match (true) {
            ! $this->isAnswered => [0, 0],
            $this->input + $this->output > $this->sent + $this->written => [$this->input, $this->output],
            default => [$this->sent, $this->written],
        };
    }

    /**
     * Of a step that ended. One whose provider counts none is taken at four bytes a token.
     *
     * @return array{int, int} The input and the output.
     */
    public function ofWhole(): array
    {
        return $this->input + $this->output > 0 ? [$this->input, $this->output] : [intdiv($this->sent, 4), intdiv($this->written, 4)];
    }
}
