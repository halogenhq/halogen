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
        return self::capitalized($this->modelLabel());
    }

    /** A column's, as in `Published at`. */
    public function label(): string
    {
        return mb_ucfirst($this->modelLabel());
    }

    public function slug(): string
    {
        return self::plural($this->id());
    }

    public function modelLabel(): string
    {
        return implode(' ', $this->words);
    }

    public function pluralModelLabel(): string
    {
        return self::plural($this->modelLabel());
    }

    public function navigationLabel(): string
    {
        return self::capitalized($this->pluralModelLabel());
    }

    /** An English text with its last word in the plural. A word ends at a space or a dash. */
    public static function plural(string $text): string
    {
        return (string) preg_replace_callback('/[^ -]+$/D', fn (array $word): string => self::inflector()->pluralize($word[0]), $text);
    }

    /** A text with a capital at the start of each word. */
    public static function capitalized(string $text): string
    {
        return (string) preg_replace_callback("/(?<![\\p{L}\\p{N}'’])\\p{L}/u", fn (array $letter): string => mb_strtoupper($letter[0]), $text);
    }

    // English, whatever language a host gives `Pluralizer::useLanguage()`, since a slug is part of a URL.
    private static function inflector(): Inflector
    {
        return self::$inflector ??= InflectorFactory::create()->build();
    }
}
