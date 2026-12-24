<?php

declare(strict_types=1);

namespace Halogen\Assistant;

use Illuminate\Support\Facades\Date;

/**
 * A call that waits for the user, as it runs once they approve. It holds the keys of what a selection matched, so that a
 * record that comes to match it since isn't touched.
 *
 * @internal
 */
final readonly class FrozenCall
{
    /**
     * @param  string  $id  The approval's.
     * @param  array<mixed>  $arguments
     * @param  string  $expiresAt  In RFC 3339.
     * @param  bool|null  $approved  Null until the user answers.
     */
    public function __construct(public string $id, public string $toolCallId, public string $tool, public array $arguments, public string $expiresAt, public ?bool $approved = null) {}

    public static function read(Fields $frozen): self
    {
        $approved = $frozen->values['approved'] ?? null;

        return new self($frozen->text('id'), $frozen->text('toolCallId'), $frozen->text('tool'), $frozen->map('arguments'), $frozen->text('expiresAt'), is_bool($approved) ? $approved : null);
    }

    public function answered(bool $approved): self
    {
        return new self($this->id, $this->toolCallId, $this->tool, $this->arguments, $this->expiresAt, $approved);
    }

    public function hasLapsed(): bool
    {
        return Date::parse($this->expiresAt)->isPast();
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return ['id' => $this->id, 'toolCallId' => $this->toolCallId, 'tool' => $this->tool, 'arguments' => $this->arguments, 'expiresAt' => $this->expiresAt, 'approved' => $this->approved];
    }
}
