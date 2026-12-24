<?php

declare(strict_types=1);

namespace Halogen\Http;

use Closure;
use Halogen\I18n\Catalogs;
use MessageFormatter;

/**
 * The renderer's messages in a locale.
 *
 * @internal
 */
final class Catalog
{
    private string $json {
        get => $this->json ??= ($this->read)();
    }

    /** @var array<string, string> */
    public private(set) array $messages {
        get => $this->messages ??= $this->decode();
    }

    /**
     * @param  string  $locale  A BCP 47 tag.
     * @param  Closure(): string  $read
     */
    public function __construct(public readonly string $locale, private readonly Closure $read) {}

    /** The one of the request's locale. */
    public static function current(): self
    {
        return app(Catalogs::class)->current();
    }

    public function module(): string
    {
        return "export default {$this->json};\n";
    }

    public function find(string $key): ?string
    {
        return $this->messages[$key] ?? null;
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

    /** @param array<string, string|int> $replace */
    public function choice(string $key, int $count, array $replace = []): string
    {
        $form = $this->form($count);

        return $this->message($key.'.'.(isset($this->messages["{$key}.{$form}"]) ? $form : 'other'), ['count' => $count, ...$replace]);
    }

    /** The plural form that the language gives the count. Without the intl extension, English's. */
    private function form(int $count): string
    {
        $form = class_exists(MessageFormatter::class)
            ? MessageFormatter::formatMessage($this->locale, '{0, plural, zero{zero} one{one} two{two} few{few} many{many} other{other}}', [$count])
            : false;

        return $form ?: ($count === 1 ? 'one' : 'other');
    }

    /** @return array<string, string> */
    private function decode(): array
    {
        /** @var array<string, string> */
        return json_decode($this->json, true, flags: JSON_THROW_ON_ERROR);
    }
}
