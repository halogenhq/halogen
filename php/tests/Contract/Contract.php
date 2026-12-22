<?php

declare(strict_types=1);

namespace Halogen\Tests\Contract;

use Opis\JsonSchema\CompliantValidator;
use Opis\JsonSchema\Errors\ErrorFormatter;

final class Contract
{
    private const string BASE = 'https://halogen.test/';

    private static ?CompliantValidator $validator = null;

    /**
     * What the contract has against a value, whose objects are decoded as objects.
     *
     * @param  string  $schema  A schema's path from the repository's root, with its definition.
     * @return array<string, list<string>>
     */
    public static function problems(string $schema, mixed $value): array
    {
        if (self::$validator === null) {
            self::$validator = new CompliantValidator;
            self::$validator->resolver()?->registerPrefix(self::BASE, self::root());
        }
        $error = self::$validator->uriValidation($value, self::BASE.$schema);

        /** @var array<string, list<string>> */
        return $error === null ? [] : (new ErrorFormatter)->format($error);
    }

    public static function root(): string
    {
        return dirname(__DIR__, 3);
    }

    /** @return array<string, object> Each JSON file of a directory by its name. */
    public static function files(string $directory): array
    {
        $files = [];
        foreach (glob(self::root()."/{$directory}/*.json") ?: [] as $path) {
            $file = json_decode((string) file_get_contents($path), flags: JSON_THROW_ON_ERROR);
            assert(is_object($file));
            $files[basename($path)] = $file;
        }

        return $files;
    }
}
