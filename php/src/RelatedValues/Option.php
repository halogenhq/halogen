<?php

declare(strict_types=1);

namespace Halogen\RelatedValues;

/** An option of a related value. */
final class Option
{
    /** @internal */
    public private(set) ?string $description = null;

    /** @internal */
    public private(set) ?string $image = null;

    /**
     * @internal
     *
     * @var array<string, mixed>|null
     */
    public private(set) ?array $props = null;

    /** @internal */
    public private(set) bool $isDisabled = false;

    private function __construct(public readonly string $value, public readonly string $label) {}

    public static function make(string $value, string $label): self
    {
        return new self($value, $label);
    }

    public function description(string $description): self
    {
        $this->description = $description;

        return $this;
    }

    /** Gives a component of your own the image to draw beside the label. A checkbox list draws none. */
    public function image(string $url): self
    {
        $this->image = $url;

        return $this;
    }

    /** @param array<string, mixed> $props What a component of your own takes beside the label, for any user who finds the option to read. */
    public function props(array $props): self
    {
        $this->props = $props;

        return $this;
    }

    /** Shows the option without offering it. A save refuses it too, unless the record holds it. */
    public function disabled(): self
    {
        $this->isDisabled = true;

        return $this;
    }
}
