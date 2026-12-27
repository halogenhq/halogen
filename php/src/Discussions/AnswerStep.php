<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\Assistant\Model\StepListener;
use Halogen\Assistant\StepTokens;
use RuntimeException;

/**
 * Hears the model answer a discussion, for its tokens and its time alone.
 *
 * @internal
 */
final class AnswerStep implements StepListener
{
    // Before the job's own timeout, which ends the worker.
    private const int SECONDS = 80;

    public readonly StepTokens $tokens;

    private readonly float $startedAt;

    public function __construct(int $sent)
    {
        $this->tokens = new StepTokens($sent);
        $this->startedAt = microtime(true);
    }

    public function text(string $delta): void
    {
        $this->tokens->answers();
        $this->tokens->wrote($delta);
        $this->beat();
    }

    public function used(int $input, int $output): void
    {
        $this->tokens->answers();
        $this->tokens->counted($input, $output);
    }

    public function waits(float $seconds): void {}

    public function beat(int $seconds = 0): void
    {
        if (microtime(true) - $this->startedAt > self::SECONDS) {
            throw new RuntimeException('The AI provider took over '.self::SECONDS.' seconds to answer in a discussion.');
        }
    }
}
