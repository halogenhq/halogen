<?php

declare(strict_types=1);

namespace Halogen\Assistant;

/**
 * Reads what a row keeps as JSON, or what the model or the browser sent, whose shape nothing promises.
 *
 * @internal
 */
final readonly class Fields
{
    /** @param array<mixed> $values */
    private function __construct(public array $values) {}

    public static function of(mixed $values): self
    {
        return new self(is_array($values) ? $values : []);
    }

    /** @return list<self> */
    public function each(string $name): array
    {
        return array_values(array_map(self::of(...), array_filter($this->list($name), is_array(...))));
    }

    public function text(string $name): string
    {
        return $this->textOr($name) ?? '';
    }

    public function textOr(string $name): ?string
    {
        $value = $this->values[$name] ?? null;

        return is_string($value) ? $value : null;
    }

    public function number(string $name): int
    {
        $value = $this->values[$name] ?? null;

        return is_int($value) ? $value : 0;
    }

    public function flag(string $name): bool
    {
        return ($this->values[$name] ?? null) === true;
    }

    /** @return array<string, mixed> */
    public function map(string $name): array
    {
        $value = $this->values[$name] ?? null;

        /** @var array<string, mixed> */
        return is_array($value) ? $value : [];
    }

    /** @return list<mixed> */
    public function list(string $name): array
    {
        $value = $this->values[$name] ?? null;

        return is_array($value) ? array_values($value) : [];
    }

    /** @return list<string> */
    public function texts(string $name): array
    {
        return array_values(array_filter($this->list($name), is_string(...)));
    }
}
