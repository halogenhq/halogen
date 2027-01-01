<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Illuminate\Support\Str;

/** A text that a media carries, such as its credit. Spatie keeps it as the custom property of the same key. */
final class MediaProperty
{
    // Spatie's own settings of a media's file and of a zip.
    private const array RESERVED = ['custom_headers', 'zip_filename_prefix'];

    /** @internal */
    public private(set) ?string $helperText = null;

    /** @internal */
    public private(set) bool $isRequired = false;

    /** @internal */
    public private(set) bool $isTranslatable = false;

    private function __construct(
        /** @internal */
        public private(set) string $key,
        /** @internal */
        public private(set) string $label,
        /** @internal */
        public private(set) int $maxLength = 255,
        /** @internal */
        public private(set) bool $isMultiline = false,
        /** @internal Whether it stands for an image that a reader doesn't see. */
        public readonly bool $isAlternative = false,
        /** @internal Whether a view page shows it under the image. */
        public readonly bool $isUnderImage = false,
    ) {}

    /** A text of your own, such as `make('licence')`. */
    public static function make(string $key): self
    {
        return new self($key, Str::ucfirst(str_replace(['_', '-'], ' ', Str::snake($key))));
    }

    /** What an image shows, for a reader who doesn't see it. A decorative image has none. Its key is `alt`. */
    public static function alternativeText(): self
    {
        return new self('alt', 'Alternative text', isAlternative: true);
    }

    public static function caption(): self
    {
        return new self('caption', 'Caption', maxLength: 1000, isMultiline: true, isUnderImage: true);
    }

    public static function credit(): self
    {
        return new self('credit', 'Credit', isUnderImage: true);
    }

    /** The key of the custom property, where the application keeps the text under another. */
    public function key(string $key): self
    {
        $this->key = $key;

        return $this;
    }

    /** The application's `lang` files translate it. */
    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    /** The application's `lang` files translate it. */
    public function helperText(string $text): self
    {
        $this->helperText = $text;

        return $this;
    }

    public function multiline(): self
    {
        $this->isMultiline = true;

        return $this;
    }

    public function maxLength(int $characters): self
    {
        $this->maxLength = $characters;

        return $this;
    }

    /** Refuses a save while a media lacks the text, one from before it too. A decorative image needs no alternative text. */
    public function required(): self
    {
        $this->isRequired = true;

        return $this;
    }

    /**
     * Takes a text in each of the panel's content languages, each under its tag, as `alt.en`. Without content languages it
     * takes one text. A required one needs the main language's.
     */
    public function translatable(): self
    {
        $this->isTranslatable = true;

        return $this;
    }

    /**
     * @internal
     *
     * @param  list<self>  $properties
     * @return list<string>
     */
    public static function problems(array $properties): array
    {
        $keys = array_map(fn (self $property): string => $property->key, $properties);

        return [
            ...array_map(fn (string $key): string => "has two properties with the key [{$key}].", array_keys(array_filter(array_count_values($keys), fn (int $count): bool => $count > 1))),
            ...array_map(
                fn (string $key): string => "has a property with the key [{$key}]. A key has letters, digits, dashes and underscores.",
                array_values(array_filter($keys, fn (string $key): bool => preg_match('/^[A-Za-z0-9_-]+$/D', $key) !== 1)),
            ),
            ...array_map(fn (string $key): string => "has a property with the key [{$key}], which Spatie reads for itself.", array_values(array_intersect($keys, self::RESERVED))),
        ];
    }
}
