<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Countable;
use Halogen\Http\Catalog;
use Illuminate\Contracts\Translation\Translator;

/**
 * Words the validator's messages as the panel does. What Halogen has no message for is the application's.
 *
 * @internal
 */
final readonly class PanelTranslator implements Translator
{
    // Laravel's rule of a closure and its validator hold each other, so the validator's translator holds no catalog.
    public function __construct(private Translator $translator) {}

    /** @param array<string, mixed> $replace */
    public function get($key, array $replace = [], $locale = null)
    {
        $message = Catalog::current()->find($key);

        return $message === null
            ? $this->translator->get($key, $replace, $locale)
            : Catalog::fill($message, array_filter($replace, fn (mixed $value): bool => is_string($value) || is_int($value)));
    }

    /**
     * @param  Countable|array<mixed>|int|float  $number
     * @param  array<string, mixed>  $replace
     */
    public function choice($key, $number, array $replace = [], $locale = null)
    {
        return $this->translator->choice($key, $number, $replace, $locale);
    }

    public function getLocale()
    {
        return $this->translator->getLocale();
    }

    public function setLocale($locale)
    {
        $this->translator->setLocale($locale);
    }
}
