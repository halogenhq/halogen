<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Lexicon;

use Halogen\I18n\Translation;
use Halogen\I18n\TranslationDriver;
use Illuminate\Database\Eloquent\Model;

final class TermTranslations implements TranslationDriver
{
    public function isTranslatable(Model $model, string $column): bool
    {
        return $model instanceof Term && $column === 'summary';
    }

    public function getTranslation(Model $record, string $column, string $locale, bool $fallback): ?Translation
    {
        $values = $this->values($record, $column);
        foreach ($fallback ? [$locale, 'en'] : [$locale] as $one) {
            if (($values[$one] ?? '') !== '') {
                return new Translation($values[$one], $one);
            }
        }

        return null;
    }

    public function setTranslation(Model $record, string $column, string $locale, string $value): void
    {
        $record->setAttribute($column, [...$this->values($record, $column), $locale => $value]);
    }

    public function forgetTranslation(Model $record, string $column, string $locale): void
    {
        $record->setAttribute($column, array_diff_key($this->values($record, $column), [$locale => true]));
    }

    public function fallbackLocale(): string
    {
        return 'en';
    }

    /** @return array<string, string> */
    private function values(Model $record, string $column): array
    {
        /** @var array<string, string> */
        return $record->getAttribute($column) ?? [];
    }
}
