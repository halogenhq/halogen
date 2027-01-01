<?php

declare(strict_types=1);

namespace Halogen\Translatable;

use Halogen\I18n\Translation;
use Halogen\I18n\TranslationDriver;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;
use Spatie\Translatable\HasTranslations;
use Spatie\Translatable\Translatable;

/**
 * The columns that a model translates with laravel-translatable's `HasTranslations`.
 *
 * @internal
 */
final readonly class TranslatableDriver implements TranslationDriver
{
    public function __construct(private Translatable $settings) {}

    public function isTranslatable(Model $model, string $column): bool
    {
        return self::hasTranslations($model) && $model->isTranslatableAttribute($column);
    }

    /**
     * With `$fallback` as the model reads it, through its accessor. Without, as the column stores it: the edit form saves what
     * it shows, and the mutator would run on the accessor's text.
     */
    public function getTranslation(Model $record, string $column, string $locale, bool $fallback): ?Translation
    {
        $record = self::translated($record);
        $held = $record->getTranslations($column);
        if (! $fallback) {
            return self::of($held[$locale] ?? null, $locale);
        }

        return self::of($record->getTranslation($column, $locale, $record->useFallbackLocale()), $this->source($record, array_keys($held), $locale));
    }

    public function setTranslation(Model $record, string $column, string $locale, string $value): void
    {
        self::translated($record)->setTranslation($column, $locale, $value);
    }

    public function forgetTranslation(Model $record, string $column, string $locale): void
    {
        self::translated($record)->forgetTranslation($column, $locale);
    }

    /** A search reads no record, and so no model's own. */
    public function fallbackLocale(): ?string
    {
        return $this->settings->fallbackLocale ?? config('app.fallback_locale');
    }

    /**
     * The locale that laravel-translatable reads the value from, in its order, since it doesn't say.
     *
     * @param  list<int|string>  $held
     */
    private function source(Model $record, array $held, string $locale): string
    {
        if (in_array($locale, $held, true) || ! $record->useFallbackLocale()) {
            return $locale;
        }
        $fallback = (method_exists($record, 'getFallbackLocale') ? $record->getFallbackLocale() : null) ?? $this->fallbackLocale();

        return match (true) {
            in_array($fallback, $held, true) => (string) $fallback,
            $this->settings->fallbackAny => (string) ($held[0] ?? $locale),
            default => $locale,
        };
    }

    private static function of(mixed $value, string $locale): ?Translation
    {
        return is_scalar($value) && (string) $value !== '' ? new Translation((string) $value, $locale) : null;
    }

    private static function hasTranslations(Model $model): bool
    {
        return in_array(HasTranslations::class, class_uses_recursive($model), true);
    }

    private static function translated(Model $record): Model
    {
        return self::hasTranslations($record) ? $record : throw new InvalidArgumentException($record::class.' has no translations: use '.HasTranslations::class.' in it.');
    }
}
