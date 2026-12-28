<?php

declare(strict_types=1);

namespace Halogen\Testing;

use DateTimeImmutable;
use Halogen\Form\Field;
use Halogen\Resource;
use Illuminate\Support\Facades\File;
use PHPUnit\Framework\Assert;
use Throwable;

/**
 * What a user sees of a resource, without what differs from run to run or tells a secret.
 *
 * @internal
 */
final class SchemaSnapshot
{
    private const array SECRETS = ['token', 'csrf', 'xsrf', 'password', 'secret', 'apikey'];

    /** @param Resource<*> $resource */
    public static function assert(Resource $resource, HalogenPage $page, string $name): void
    {
        $schema = $page->prop('resource');
        Assert::assertIsArray($schema, "The list of {$resource->path()} didn't open.");
        unset($schema['iconNodes']);
        $own = array_map(fn (Field $field): string => $field->name(), array_filter($resource->resolveForm()->fields, fn (Field $field): bool => $field->hasDefaultUsing()));
        $schema['form'] = self::withoutDefaults($schema['form'] ?? null, $own);
        $text = json_encode(self::redacted($schema), JSON_THROW_ON_ERROR | JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE)."\n";
        $path = base_path('tests/snapshots/'.str_replace('/', '.', $resource->declaredPath()).".{$name}.json");
        $kept = File::exists($path) ? File::get($path) : null;
        if ($kept !== $text) {
            File::ensureDirectoryExists(dirname($path));
            File::put($path, $text);
        }
        $isCI = ! in_array(getenv('CI'), [false, '', 'false'], true);
        Assert::assertFalse($kept === null && $isCI, "{$path} doesn't exist. Run the test on your machine, which writes it, and commit it.");
        Assert::assertSame($kept ?? $text, $text, "{$path} differed, and is written again. Review it, commit it and run the test again.");
    }

    /** @param list<string>|array<int, string> $names */
    private static function withoutDefaults(mixed $form, array $names): mixed
    {
        if (! is_array($form)) {
            return $form;
        }
        if (array_key_exists('default', $form) && in_array($form['name'] ?? null, $names, true)) {
            $form['default'] = '[defaultUsing]';
        }

        return array_map(fn (mixed $held): mixed => self::withoutDefaults($held, $names), $form);
    }

    /** @internal */
    public static function redacted(mixed $value): mixed
    {
        if (is_array($value)) {
            $kept = [];
            foreach ($value as $key => $held) {
                $kept[$key] = is_string($key) && ! is_array($held) && self::isSecret($key) ? '[redacted]' : self::redacted($held);
            }

            return $kept;
        }
        if (! is_string($value)) {
            return $value;
        }
        if (self::isMoment($value)) {
            return '[timestamp]';
        }
        $url = rtrim(config()->string('app.url'), '/');
        $value = $url !== '' && str_starts_with($value, $url) ? '{APP_URL}'.substr($value, strlen($url)) : $value;

        return preg_replace('/([?&]signature=)[^&]*/', '$1[redacted]', $value);
    }

    private static function isSecret(string $key): bool
    {
        $key = strtolower(str_replace(['_', '-'], '', $key));

        return array_any(self::SECRETS, fn (string $secret): bool => str_ends_with($key, $secret));
    }

    // A day alone holds from run to run.
    private static function isMoment(string $text): bool
    {
        if (preg_match('/^\d{4}-\d{2}-\d{2}[T ]\d{2}:\d{2}/', $text) !== 1) {
            return false;
        }
        try {
            new DateTimeImmutable($text);
        } catch (Throwable) {
            return false;
        }

        return true;
    }
}
