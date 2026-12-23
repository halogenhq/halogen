<?php

declare(strict_types=1);

namespace Halogen\Support;

use Doctrine\Inflector\Inflector;
use Doctrine\Inflector\InflectorFactory;

/**
 * What the wire and the panel call something, from the name that the code declares or the label that a host gives.
 *
 * @internal
 */
final class Name
{
    private static ?Inflector $inflector = null;

    /** @var list<string> */
    private readonly array $words;

    public function __construct(string $name)
    {
        $words = preg_split('/[^\p{L}\p{N}]+|(?<=[\p{Ll}\p{N}])(?=\p{Lu})|(?<=\p{Lu})(?=\p{Lu}\p{Ll})/u', $name, flags: PREG_SPLIT_NO_EMPTY);
        $this->words = array_map(mb_strtolower(...), $words ?: []);
    }

    public function id(): string
    {
        return implode('-', $this->words);
    }

    public function title(): string
    {
        return self::capitalize($this->modelLabel());
    }

    /** A column's, as in `Published at`. */
    public function label(): string
    {
        return mb_ucfirst($this->modelLabel());
    }

    public function slug(): string
    {
        return implode('-', $this->plural());
    }

    public function modelLabel(): string
    {
        return implode(' ', $this->words);
    }

    public function pluralModelLabel(): string
    {
        return implode(' ', $this->plural());
    }

    public function navigationLabel(): string
    {
        return self::capitalize($this->pluralModelLabel());
    }

    /** @return list<string> */
    private function plural(): array
    {
        $words = $this->words;
        $last = array_pop($words);

        return $last === null ? [] : [...$words, self::inflector()->pluralize($last)];
    }

    private static function capitalize(string $label): string
    {
        return implode(' ', array_map(mb_ucfirst(...), explode(' ', $label)));
    }

    // English, whatever language a host gives `Pluralizer::useLanguage()`, since a slug is part of a URL.
    private static function inflector(): Inflector
    {
        return self::$inflector ??= InflectorFactory::create()->build();
    }
}
