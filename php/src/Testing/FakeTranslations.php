<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\I18n\Translation;
use Halogen\I18n\TranslationDriver;
use Illuminate\Database\Eloquent\Model;

/**
 * Stands in for the driver of a translations package. It keeps each value in the column itself, which the model casts to an
 * array by language. The container gives it to the panel in the real one's place:
 *
 *     app()->instance(ProductTranslations::class, FakeTranslations::make()->translates(Product::class, 'summary')->fallback('en'));
 */
final class FakeTranslations implements TranslationDriver
{
    /** @var array<class-string<Model>, list<string>> */
    private array $columns = [];

    private ?string $fallback = null;

    public static function make(): self
    {
        return new self;
    }

    /** @param class-string<Model> $model */
    public function translates(string $model, string $column, string ...$others): self
    {
        $this->columns[$model] = [...$this->columns[$model] ?? [], $column, ...array_values($others)];

        return $this;
    }

    /** The language whose value shows where a record has none in the one asked for. */
    public function fallback(string $locale): self
    {
        $this->fallback = $locale;

        return $this;
    }

    public function isTranslatable(Model $model, string $column): bool
    {
        return in_array($column, $this->columns[$model::class] ?? [], true);
    }

    public function getTranslation(Model $record, string $column, string $locale, bool $fallback): ?Translation
    {
        $values = self::values($record, $column);
        foreach (array_filter([$locale, $fallback ? $this->fallback : null]) as $one) {
            if (($values[$one] ?? '') !== '') {
                return new Translation($values[$one], $one);
            }
        }

        return null;
    }

    public function setTranslation(Model $record, string $column, string $locale, string $value): void
    {
        $record->setAttribute($column, [...self::values($record, $column), $locale => $value]);
    }

    public function forgetTranslation(Model $record, string $column, string $locale): void
    {
        $record->setAttribute($column, array_diff_key(self::values($record, $column), [$locale => true]));
    }

    public function fallbackLocale(): ?string
    {
        return $this->fallback;
    }

    /** @return array<string, string> */
    private static function values(Model $record, string $column): array
    {
        /** @var array<string, string> */
        return $record->getAttribute($column) ?? [];
    }
}
