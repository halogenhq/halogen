<?php

declare(strict_types=1);

namespace Halogen\MediaLibrary;

use Illuminate\Contracts\JsonSchema\JsonSchema;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\JsonSchema\Types\Type;
use Spatie\MediaLibrary\MediaCollections\Models\Media;

/**
 * The declared properties over a media's custom properties. One that the application keeps in another shape than a text is
 * left alone.
 *
 * @internal
 */
final readonly class MediaTexts
{
    /**
     * @param  list<MediaProperty>  $properties
     * @param  array<string, string>  $locales  The names of the panel's content languages by their tags, the main one first.
     */
    public function __construct(private array $properties, private array $locales) {}

    public function isEmpty(): bool
    {
        return $this->properties === [];
    }

    /**
     * What a user may edit of the media, as an item of the field has it.
     *
     * @param  array<string, mixed>  $stored  The media's custom properties.
     * @return array{properties?: array<string, string|null|array<string, string|null>>, decorative?: bool}
     */
    public function of(array $stored, ?string $type): array
    {
        $texts = [];
        foreach ($this->editable($stored, $type) as $property) {
            $value = $stored[$property->key] ?? null;
            $texts['properties'][$property->key] = $this->isTranslated($property) ? $this->each($value) : (is_string($value) && $value !== '' ? $value : null);
            if ($property->isAlternative) {
                $texts['decorative'] = $value === '';
            }
        }

        return $texts;
    }

    /**
     * The media's custom properties with the sent texts.
     *
     * @param  array<string, mixed>  $stored
     * @return array<string, mixed>
     */
    public function into(array $stored, ?string $type, SentTexts $sent): array
    {
        foreach ($this->editable($stored, $type) as $property) {
            $key = $property->key;
            if ($property->isAlternative && $sent->decorative === true) {
                $stored[$key] = '';

                continue;
            }
            $isSent = array_key_exists($key, $sent->properties);
            if (! $isSent && ! ($property->isAlternative && $sent->decorative === false && ($stored[$key] ?? null) === '')) {
                continue;
            }
            $text = $isSent ? $sent->properties[$key] : null;
            $value = $this->isTranslated($property) ? $this->merged($stored[$key] ?? null, is_array($text) ? $text : []) : (is_string($text) ? trim($text) : '');
            // A text that is gone takes its key along, since an empty alternative text says that the image is decorative.
            if ($value === '' || $value === []) {
                unset($stored[$key]);
            } else {
                $stored[$key] = $value;
            }
        }

        return $stored;
    }

    /**
     * What is wrong with the texts that the media would have.
     *
     * @param  array<string, mixed>  $stored
     */
    public function problem(array $stored, ?string $type, SentTexts $sent, string $name): ?string
    {
        $editable = $this->editable($stored, $type);
        if ($sent->isBroken || array_any($editable, fn (MediaProperty $property): bool => isset($sent->properties[$property->key]) && is_array($sent->properties[$property->key]) !== $this->isTranslated($property))) {
            return trans()->string('The media\'s texts aren\'t valid.');
        }
        $after = $this->into($stored, $type, $sent);
        foreach ($editable as $property) {
            $texts = $this->labelled($property, $after[$property->key] ?? null);
            $label = array_key_first($texts);
            if ($property->isRequired && $texts[$label] === null && ! ($property->isAlternative && ($after[$property->key] ?? null) === '')) {
                return trans()->string(':property of :name is required.', ['property' => $label, 'name' => $name]);
            }
            $before = $this->labelled($property, $stored[$property->key] ?? null);
            foreach ($texts as $label => $text) {
                // A longer text of the application's own stays as long as nobody changes it.
                if (mb_strlen($text ?? '') > $property->maxLength && $text !== $before[$label]) {
                    return trans()->string(':property of :name is longer than :count characters.', ['property' => $label, 'name' => $name, 'count' => $property->maxLength]);
                }
            }
        }

        return null;
    }

    /**
     * The texts that differ between the two, in words.
     *
     * @param  array<string, mixed>  $stored
     * @param  array<string, mixed>  $other
     * @return list<string>
     */
    public function changed(array $stored, array $other, ?string $type): array
    {
        $words = [];
        foreach ($this->editable($stored, $type) as $property) {
            $value = $stored[$property->key] ?? null;
            if ($property->isAlternative && $value === '' && ($other[$property->key] ?? null) !== '') {
                $words[] = __($property->label).': '.__('Decorative image');
            }
            $texts = $this->labelled($property, $value);
            foreach (array_diff_assoc(array_filter($texts, is_string(...)), array_filter($this->labelled($property, $other[$property->key] ?? null), is_string(...))) as $label => $text) {
                $words[] = "{$label}: {$text}";
            }
        }

        return $words;
    }

    /**
     * The text that stands for the media's image, and the line under it, in the reader's language.
     *
     * @return array{string, string|null}
     */
    public function shown(Media $media): array
    {
        $name = $media->name;
        $lines = [];
        foreach ($this->editable($media->custom_properties, $media->mime_type) as $property) {
            $value = $media->custom_properties[$property->key] ?? null;
            $text = $this->isTranslated($property) ? $this->inReadersLanguage($value) : $value;
            if ($property->isAlternative) {
                $name = $value === '' ? '' : ($text ?? $name);
            } elseif ($property->isUnderImage && is_string($text) && $text !== '') {
                $lines[] = $text;
            }
        }

        return [$name, $lines === [] ? null : implode(' · ', $lines)];
    }

    public function hasAlternativeText(): bool
    {
        return $this->alternativeText() !== null;
    }

    /**
     * Keeps the images with an alternative text, among them the decorative ones, or those that lack one in any language.
     *
     * @param  Builder<covariant Model>  $media
     */
    public function narrow(Builder $media, bool $isDescribed): void
    {
        $property = $this->alternativeText();
        if ($property === null) {
            return;
        }
        $path = "custom_properties->{$property->key}";
        $locales = $this->isTranslated($property) ? array_keys($this->locales) : [];
        $media->whereLike('mime_type', 'image/%');
        if ($isDescribed) {
            $media->whereNotNull($path)->when($locales !== [], fn (Builder $query) => $query->where(
                fn (Builder $query) => $query->where($path, '')->orWhere(function (Builder $query) use ($path, $locales): void {
                    foreach ($locales as $locale) {
                        $query->whereNotNull("{$path}->{$locale}");
                    }
                }),
            ));

            return;
        }
        $media->where(function (Builder $query) use ($path, $locales): void {
            $query->whereNull($path);
            if ($locales !== []) {
                $query->orWhere(fn (Builder $query) => $query->where($path, '!=', '')->where(function (Builder $query) use ($path, $locales): void {
                    foreach ($locales as $locale) {
                        $query->orWhereNull("{$path}->{$locale}");
                    }
                }));
            }
        });
    }

    /** @return list<string> Where the media's row holds each text. */
    public function paths(): array
    {
        return array_merge(...array_map(
            fn (MediaProperty $property): array => $this->isTranslated($property)
                ? array_map(fn (string $locale): string => "custom_properties->{$property->key}->{$locale}", array_keys($this->locales))
                : ["custom_properties->{$property->key}"],
            $this->properties,
        ));
    }

    /** @return array{properties: list<array<string, mixed>>, languages: list<array{code: string, label: string}>} What the form of the texts draws. */
    public function props(): array
    {
        return [
            'properties' => array_map(fn (MediaProperty $property): array => [
                'key' => $property->key,
                'label' => __($property->label),
                'helperText' => $property->helperText === null ? null : __($property->helperText),
                'multiline' => $property->isMultiline,
                'maxLength' => $property->maxLength,
                'required' => $property->isRequired,
                'translatable' => $this->isTranslated($property),
                'decorative' => $property->isAlternative,
            ], $this->properties),
            'languages' => array_any($this->properties, $this->isTranslated(...))
                ? array_map(fn (string $code, string $label): array => ['code' => $code, 'label' => __($label)], array_keys($this->locales), $this->locales)
                : [],
        ];
    }

    /** @return array<string, string> The words of the form. */
    public static function labels(): array
    {
        return [
            'decorative' => __('Decorative image'),
            'decorativeHelp' => __('A screen reader skips it.'),
            'notEditable' => __('The application keeps this text in another form, so it can\'t be edited here.'),
        ];
    }

    /** @return array<string, Type> */
    public function schema(JsonSchema $schema): array
    {
        if ($this->properties === []) {
            return [];
        }
        $texts = [];
        foreach ($this->properties as $property) {
            $text = fn (): Type => $schema->string()->nullable();
            $texts[$property->key] = ($this->isTranslated($property) ? $schema->object(array_map($text, $this->locales)) : $text())->description(__($property->label));
        }

        return [
            'properties' => $schema->object($texts)->description('The texts of the media. One that a write leaves out stays, and null removes one.'),
            ...($this->hasAlternativeText() ? ['decorative' => $schema->boolean()->description('Whether the image needs no alternative text.')] : []),
        ];
    }

    private function alternativeText(): ?MediaProperty
    {
        return array_find($this->properties, fn (MediaProperty $property): bool => $property->isAlternative);
    }

    private function isTranslated(MediaProperty $property): bool
    {
        return $property->isTranslatable && $this->locales !== [];
    }

    /**
     * @param  array<string, mixed>  $stored
     * @return list<MediaProperty>
     */
    private function editable(array $stored, ?string $type): array
    {
        return array_values(array_filter($this->properties, function (MediaProperty $property) use ($stored, $type): bool {
            $value = $stored[$property->key] ?? null;
            $isText = $value === null || is_string($value);

            return (! $property->isAlternative || str_starts_with((string) $type, 'image/'))
                && ($isText || $this->isTranslated($property) && is_array($value) && array_all($value, fn (mixed $text, int|string $locale): bool => is_string($locale) && ($text === null || is_string($text))));
        }));
    }

    /** @return array<string, string|null> The text of each language, where one from before the property had several is the main language's. */
    private function each(mixed $value): array
    {
        $texts = is_array($value) ? $value : [array_key_first($this->locales) => $value];

        return array_map(fn (string $locale): ?string => is_string($texts[$locale] ?? null) && $texts[$locale] !== '' ? $texts[$locale] : null, array_combine(array_keys($this->locales), array_keys($this->locales)));
    }

    /**
     * @param  array<string, string|null>  $sent
     * @return array<string, string> With the texts of languages that the panel doesn't have.
     */
    private function merged(mixed $value, array $sent): array
    {
        $texts = is_array($value) ? $value : [(string) array_key_first($this->locales) => $value];
        foreach (array_intersect_key($sent, $this->locales) as $locale => $text) {
            $texts[$locale] = trim($text ?? '');
        }

        return array_filter($texts, fn (mixed $text): bool => is_string($text) && $text !== '');
    }

    /** @return non-empty-array<string, string|null> Each text by its label, which names the language of one that has several. */
    private function labelled(MediaProperty $property, mixed $value): array
    {
        $label = __($property->label);
        if (! $this->isTranslated($property)) {
            return [$label => is_string($value) && $value !== '' ? $value : null];
        }
        $texts = [];
        foreach ($this->each($value) as $locale => $text) {
            $texts["{$label} (".__($this->locales[$locale]).')'] = $text;
        }

        return $texts === [] ? [$label => null] : $texts;
    }

    private function inReadersLanguage(mixed $value): ?string
    {
        $texts = array_filter($this->each($value), is_string(...));

        return $texts[str_replace('_', '-', app()->getLocale())] ?? array_first($texts);
    }
}
