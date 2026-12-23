<?php

declare(strict_types=1);

namespace Halogen\Form;

use Carbon\CarbonInterface;
use Halogen\Http\Catalog;

/** @internal */
trait StepsMinutes
{
    private ?int $minutesStep = null;

    private bool $isNative = false;

    private ?bool $hasSeconds = null;

    /** Lists the minutes in steps from the hour, as 0, 15, 30 and 45 for 15. */
    public function minutesStep(int $minutes): self
    {
        $this->minutesStep = $minutes;

        return $this;
    }

    /** Shows the seconds, where the panel's form defaults leave them out. */
    public function seconds(): self
    {
        $this->hasSeconds = true;

        return $this;
    }

    public function withoutSeconds(): self
    {
        $this->hasSeconds = false;

        return $this;
    }

    /** Shows the browser's own picker. */
    public function native(): self
    {
        $this->isNative = true;

        return $this;
    }

    private function leavesOutSeconds(): bool
    {
        return $this->minutesStep !== null || ! ($this->hasSeconds ?? FormDefaults::current()->hasSeconds);
    }

    private function stepRefusal(CarbonInterface $time): ?string
    {
        return match (true) {
            $this->minutesStep === null => null,
            $time->minute % $this->minutesStep !== 0 => Catalog::current()->message('validation.step.minutes', ['step' => $this->minutesStep]),
            $time->second !== 0 || $time->microsecond !== 0 => Catalog::current()->message('validation.whole_minutes'),
            default => null,
        };
    }

    /** @return list<string> */
    private function stepProblems(): array
    {
        return $this->minutesStep !== null && ($this->minutesStep < 1 || $this->minutesStep > 59)
            ? ["steps by {$this->minutesStep} minutes: take from 1 to 59."] : [];
    }
}
