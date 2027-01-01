<?php

declare(strict_types=1);

namespace Halogen\Action;

use Halogen\Schema\Absent;
use Halogen\Schema\RevealedValue;
use Halogen\Schema\RevealedValues as Shown;
use LogicException;
use SensitiveParameter;

/**
 * The values that a run shows once, such as a key that it just made, which `ActionResult::reveal()` opens in a dialog with a
 * button that copies each. A dump leaves the values out.
 */
final class RevealedValues
{
    private ?string $description = null;

    /** @var list<RevealedValue> */
    private array $values = [];

    private function __construct(private readonly string $title) {}

    public static function make(string $title): self
    {
        return new self($title);
    }

    /** The sentence under the title, in place of "Copy this now: it won't be shown again". */
    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    /** Adds a value under its label, such as "API key", after those before it. */
    public function value(string $label, #[SensitiveParameter] string $value): self
    {
        $this->values[] = new RevealedValue($label, $value);

        return $this;
    }

    /** @internal */
    public function toSchema(): Shown
    {
        return $this->values === []
            ? throw new LogicException('The action reveals no value: add one with RevealedValues::value().')
            : new Shown($this->title, $this->values, $this->description ?? Absent::Property);
    }

    /** @return array<string, mixed> */
    public function __debugInfo(): array
    {
        return ['title' => $this->title, 'values' => array_fill_keys(array_column($this->values, 'label'), '[redacted]')];
    }
}
