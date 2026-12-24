<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Schema\ScreenView;
use PHPUnit\Framework\Assert;

/** A screen as its viewer sees it, with each fault that keeps the assistant from showing it. */
final readonly class ScreenResolution
{
    /**
     * @internal
     *
     * @param  list<array{path: string, message: string}>  $faults
     */
    public function __construct(public ScreenView $view, public array $faults) {}

    public function assertResolved(): self
    {
        Assert::assertSame([], $this->faults, 'The screen is refused.');

        return $this;
    }

    /** Asserts that the screen is refused at the path of what it names, such as `parts[1].date`. */
    public function assertFault(string $path, string $message): self
    {
        Assert::assertContains(['path' => $path, 'message' => $message], $this->faults, "No fault [{$message}] at [{$path}]: ".json_encode($this->faults));

        return $this;
    }
}
