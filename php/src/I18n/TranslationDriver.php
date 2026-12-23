<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Illuminate\Database\Eloquent\Model;

/**
 * Reads and writes the columns that hold a value for each language, as the application's translations package does. A
 * language is a tag such as `pt-BR`. None of the methods saves the record.
 */
interface TranslationDriver
{
    /** Whether the column of the model holds translations. The boot check asks it of each `translatable()` field. */
    public function isTranslatable(Model $model, string $column): bool;

    /** The value in the language, or with `$fallback` in the one that the package falls back to. Null for no value. */
    public function getTranslation(Model $record, string $column, string $locale, bool $fallback): ?Translation;

    public function setTranslation(Model $record, string $column, string $locale, string $value): void;

    public function forgetTranslation(Model $record, string $column, string $locale): void;

    /** The language that a missing value falls back to, which a list's search looks in too. Null for none. */
    public function fallbackLocale(): ?string;
}
