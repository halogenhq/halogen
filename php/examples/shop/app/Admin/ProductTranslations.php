<?php

declare(strict_types=1);

namespace App\Admin;

// #region forms/translatable-fields/driver
use App\Models\Product;
use Halogen\I18n\Translation;
use Halogen\I18n\TranslationDriver;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;

final class ProductTranslations implements TranslationDriver
{
    public function isTranslatable(Model $model, string $column): bool
    {
        return $model instanceof Product && $column === 'summary';
    }

    public function getTranslation(Model $record, string $column, string $locale, bool $fallback): ?Translation
    {
        $summary = $this->product($record)->summary ?? [];
        foreach ($fallback ? [$locale, $this->fallbackLocale()] : [$locale] as $one) {
            if (isset($summary[$one])) {
                return new Translation($summary[$one], $one);
            }
        }

        return null;
    }

    public function setTranslation(Model $record, string $column, string $locale, string $value): void
    {
        $product = $this->product($record);
        $product->summary = [...$product->summary ?? [], $locale => $value];
    }

    public function forgetTranslation(Model $record, string $column, string $locale): void
    {
        $product = $this->product($record);
        $product->summary = array_diff_key($product->summary ?? [], [$locale => true]);
    }

    public function fallbackLocale(): string
    {
        return 'en';
    }

    private function product(Model $record): Product
    {
        return $record instanceof Product ? $record : throw new InvalidArgumentException($record::class.' has no translations.');
    }
}
// #endregion forms/translatable-fields/driver
