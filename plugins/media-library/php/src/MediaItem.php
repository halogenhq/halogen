<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

/**
 * An item of the field's value: a media that the collection keeps, by its UUID, a file that it adds, by its upload, or an
 * existing file that it copies, by the UUID of its media.
 *
 * @internal
 */
final readonly class MediaItem
{
    private const int LONGEST_NAME = 255;

    private function __construct(public ?string $uuid, public ?string $upload, public ?string $existing, public string $name, public ?Crop $crop, public SentTexts $texts, private bool $isCropBroken) {}

    public static function from(mixed $value): self
    {
        $value = is_array($value) ? $value : [];
        $text = fn (string $key): ?string => is_string($value[$key] ?? null) && $value[$key] !== '' ? $value[$key] : null;
        $crop = $value['crop'] ?? null;

        return new self(self::uuid($text('uuid')), $text('upload'), self::uuid($text('existing')), trim($text('name') ?? ''), Crop::from($crop), SentTexts::from($value), $crop !== null && Crop::from($crop) === null);
    }

    /** What is wrong with it whatever the record has. */
    public function problem(): ?string
    {
        return match (true) {
            count(array_filter([$this->uuid, $this->upload, $this->existing], fn (?string $one): bool => $one !== null)) !== 1 => trans()->string('The media isn\'t one of this record\'s collection.'),
            $this->name === '' => trans()->string('Give the media a name.'),
            mb_strlen($this->name) > self::LONGEST_NAME => trans()->string('The media\'s name is longer than :count characters.', ['count' => self::LONGEST_NAME]),
            $this->isCropBroken => trans()->string('The crop has no width or no height.'),
            default => null,
        };
    }

    /** @return array<string, mixed> What another save of the record may change. */
    public function version(): array
    {
        return ['uuid' => $this->uuid, 'upload' => $this->upload, 'existing' => $this->existing, 'name' => $this->name, 'crop' => $this->crop?->toArray(), ...$this->texts->toArray()];
    }

    private static function uuid(?string $uuid): ?string
    {
        return $uuid === null ? null : strtolower($uuid);
    }
}
