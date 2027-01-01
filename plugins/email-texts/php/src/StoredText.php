<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

/**
 * A text that the team wrote, as its row holds it.
 *
 * @internal
 */
final readonly class StoredText
{
    public function __construct(
        public int $id,
        public string $email,
        public string $locale,
        public Wording $wording,
        public int $revision,
        public ?string $updatedAt,
    ) {}

    /** It names the row too, since the text after a reset starts at the first revision again. */
    public function version(): string
    {
        return "{$this->id}-{$this->revision}";
    }

    /** Whether two spellings name one language, as `pt-BR` and `pt_BR` do. */
    public static function isLocale(string $one, string $other): bool
    {
        return strcasecmp(strtr($one, '_', '-'), strtr($other, '_', '-')) === 0;
    }

    public function isIn(string $locale): bool
    {
        return self::isLocale($this->locale, $locale);
    }
}
