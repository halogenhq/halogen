<?php

declare(strict_types=1);

namespace Halogen\Assistant\Model;

/**
 * What hears a step of the model while it comes. Each method may throw, which ends the step.
 *
 * @internal
 */
interface StepListener
{
    public function text(string $delta): void;

    /** The tokens counted so far, those of the prompt cache included. */
    public function used(int $input, int $output): void;

    public function waits(float $seconds): void;

    /** Hears about each read of the answer, at least once a second, and that the next one may last up to `$seconds`. */
    public function beat(int $seconds = 0): void;
}
