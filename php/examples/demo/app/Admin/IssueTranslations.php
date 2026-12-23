<?php

declare(strict_types=1);

namespace App\Admin;

use App\Models\Issue;
use Halogen\I18n\Translation;
use Halogen\I18n\TranslationDriver;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;

/** Reads and writes the columns that Spatie's laravel-translatable keeps in several languages. */
final class IssueTranslations implements TranslationDriver
{
    public function isTranslatable(Model $model, string $column): bool
    {
        return $model instanceof Issue && $model->isTranslatableAttribute($column);
    }

    public function getTranslation(Model $record, string $column, string $locale, bool $fallback): ?Translation
    {
        $values = $this->translated($record)->getTranslations($column);
        foreach ($fallback ? [$locale, $this->fallbackLocale()] : [$locale] as $one) {
            $value = $values[$one] ?? null;
            if (is_string($value) && $value !== '') {
                return new Translation($value, $one);
            }
        }

        return null;
    }

    public function setTranslation(Model $record, string $column, string $locale, string $value): void
    {
        $this->translated($record)->setTranslation($column, $locale, $value);
    }

    public function forgetTranslation(Model $record, string $column, string $locale): void
    {
        $this->translated($record)->forgetTranslation($column, $locale);
    }

    public function fallbackLocale(): string
    {
        return config()->string('app.fallback_locale');
    }

    private function translated(Model $record): Issue
    {
        return $record instanceof Issue ? $record : throw new InvalidArgumentException($record::class.' has no translations.');
    }
}
