<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

/**
 * The texts that a write gives a media. It keeps those that it leaves out.
 *
 * @internal
 */
final readonly class SentTexts
{
    /** @param array<string, string|null|array<string, string|null>> $properties */
    private function __construct(public array $properties, public ?bool $decorative, public bool $isBroken) {}

    /** @param array<array-key, mixed> $value */
    public static function from(array $value): self
    {
        $sent = $value['properties'] ?? [];
        $decorative = $value['decorative'] ?? null;
        $isText = fn (mixed $text): bool => $text === null || is_string($text);
        $properties = array_filter(is_array($sent) ? $sent : [], fn (mixed $text): bool => $isText($text) || is_array($text) && array_all($text, $isText));

        return new self($properties, is_bool($decorative) ? $decorative : null, ! is_array($sent) || count($properties) !== count($sent) || $decorative !== null && ! is_bool($decorative));
    }

    /** @return array<string, mixed> */
    public function toArray(): array
    {
        return ['properties' => $this->properties, 'decorative' => $this->decorative];
    }
}
