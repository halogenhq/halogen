<?php

declare(strict_types=1);

namespace Halogen\Action;

use InvalidArgumentException;

/** What an action changed that no column of its record holds, such as the roles that it gave a user. */
final class ActionChange
{
    public private(set) bool $isSecret = false;

    /** The values are any that JSON holds, and null for none. */
    private function __construct(public readonly string $name, public readonly string $label, public private(set) mixed $old, public private(set) mixed $new) {}

    /** @param string $label For the reader of the activity log. */
    public static function make(string $name, string $label, mixed $old, mixed $new): self
    {
        if ($name === '' || $label === '') {
            throw new InvalidArgumentException('A change that an action reports has a name and a label.');
        }

        return new self($name, $label, $old, $new);
    }

    /** Tells that the value changed, and neither value. */
    public function secret(): self
    {
        $this->isSecret = true;
        $this->old = $this->new = null;

        return $this;
    }
}
