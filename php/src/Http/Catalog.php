<?php

declare(strict_types=1);

namespace Halogen\Http;

use RuntimeException;

/**
 * The renderer's messages in a locale.
 *
 * @internal
 */
final class Catalog
{
    /** @var array<string, string> */
    private array $messages {
        get => $this->messages ??= $this->decode();
    }

    private function __construct(public readonly string $locale, private readonly string $json) {}

    public static function find(string $locale): ?self
    {
        $path = dirname(__DIR__, 2)."/resources/lang/{$locale}.json";
        if (preg_match('/^[A-Za-z0-9-]+$/D', $locale) !== 1 || ! is_file($path)) {
            return null;
        }

        return new self($locale, (string) file_get_contents($path));
    }

    /** The application's locale, or English where Halogen has no messages in it. */
    public static function current(): self
    {
        $locale = str_replace('_', '-', app()->getLocale());

        return self::find($locale) ?? self::find(explode('-', $locale)[0]) ?? self::find('en')
            ?? throw new RuntimeException('Halogen has no messages in English.');
    }

    public function module(): string
    {
        return "export default {$this->json};\n";
    }

    /** @param array<string, string|int> $replace */
    public function message(string $key, array $replace = []): string
    {
        return self::fill($this->messages[$key] ?? $key, $replace);
    }

    /** @param array<string, string|int> $replace */
    public static function fill(string $message, array $replace): string
    {
        $names = array_map(fn (string $name): string => ":{$name}", array_keys($replace));

        return strtr($message, array_combine($names, array_map(strval(...), $replace)));
    }

    public function choice(string $key, int $count): string
    {
        $form = $count === 1 && isset($this->messages["{$key}.one"]) ? 'one' : 'other';

        return $this->message("{$key}.{$form}", ['count' => $count]);
    }

    /** @return array<string, string> */
    private function decode(): array
    {
        /** @var array<string, string> */
        return json_decode($this->json, true, flags: JSON_THROW_ON_ERROR);
    }
}
