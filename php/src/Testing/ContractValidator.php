<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Schema\PageComponent;
use LogicException;
use Opis\JsonSchema\CompliantValidator;
use Opis\JsonSchema\Errors\ErrorFormatter;
use Opis\JsonSchema\Errors\ValidationError;
use stdClass;

/**
 * What `contract/v1` has against what the panel sends.
 *
 * @internal
 */
final class ContractValidator
{
    private const string BASE = 'https://halogen.test/';

    // Laravel's adapter sends them on every page, and the contract describes what is Halogen's.
    private const array FRAMEWORK_PROPS = ['errors', 'head'];

    private static ?CompliantValidator $validator = null;

    /** Whether the application has the package that reads a JSON Schema, which most tests of a panel do without. */
    public static function isInstalled(): bool
    {
        return class_exists(CompliantValidator::class);
    }

    /** @return list<string> */
    public static function page(HalogenPage $page, bool $isPartial = false): array
    {
        $props = clone $page->props;
        foreach (self::FRAMEWORK_PROPS as $name) {
            unset($props->{$name});
        }
        $definition = PageComponent::tryFrom($page->component) === null
            ? 'HostPageProps'
            : str_replace(['Halogen/', '/', 'OAuth'], ['', '', 'Oauth'], $page->component).'Props';
        $problems = $isPartial
            ? self::partial($definition, $props)
            : self::problems("pages.schema.json#/\$defs/{$definition}", $props, 'props');

        return [...$problems, ...self::problems('flash.schema.json#/$defs/Flash', $page->flash, 'flash')];
    }

    /** @return list<string> */
    public static function problems(string $definition, mixed $value, string $name): array
    {
        $found = self::found(self::validator()->uriValidation($value, self::BASE.$definition));

        return array_map(fn (string $at): string => "the contract refuses {$name}{$at}: ".implode(' ', $found[$at]), array_keys($found));
    }

    /**
     * What a schema of the host's own has against a value.
     *
     * @return list<string>
     */
    public static function describes(string $path, mixed $value, string $name): array
    {
        $found = self::found(self::validator()->dataValidation($value, (string) file_get_contents($path)));

        return array_map(fn (string $at): string => basename($path)." refuses {$name}{$at}: ".implode(' ', $found[$at]), array_keys($found));
    }

    /** @return array<string, list<string>> The messages by where in the value each is. */
    private static function found(?ValidationError $error): array
    {
        /** @var array<string, list<string>> */
        return $error === null ? [] : (new ErrorFormatter)->format($error);
    }

    /**
     * A partial reload holds the props that it asked for, each as the whole page would.
     *
     * @return list<string>
     */
    private static function partial(string $definition, stdClass $props): array
    {
        $known = self::properties('pages.schema.json', "/\$defs/{$definition}");
        $problems = [];
        foreach ((array) $props as $name => $value) {
            if (isset($known[$name])) {
                $problems = [...$problems, ...self::problems($known[$name], $value, "props.{$name}")];
            }
        }

        return $problems;
    }

    /** @return array<string, string> Where each property of an object is, through what it is composed of. */
    private static function properties(string $file, string $pointer): array
    {
        $node = data_get(json_decode((string) file_get_contents(self::directory()."/{$file}")), explode('/', ltrim($pointer, '/')));
        $found = [];
        foreach (array_keys((array) data_get($node, 'properties', [])) as $name) {
            $found[(string) $name] = "{$file}#{$pointer}/properties/{$name}";
        }
        $ref = data_get($node, '$ref');
        if (is_string($ref)) {
            [$other, $at] = explode('#', $ref) + [1 => ''];
            $found += self::properties($other === '' ? $file : basename($other), $at);
        }
        foreach (array_keys((array) data_get($node, 'allOf', [])) as $at) {
            $found += self::properties($file, "{$pointer}/allOf/{$at}");
        }

        return $found;
    }

    private static function validator(): CompliantValidator
    {
        if (! self::isInstalled()) {
            throw new LogicException('Halogen checks a value against a JSON Schema with opis/json-schema: run `composer require --dev opis/json-schema`.');
        }
        if (self::$validator === null) {
            self::$validator = new CompliantValidator;
            self::$validator->resolver()?->registerPrefix(self::BASE, self::directory());
        }

        return self::$validator;
    }

    private static function directory(): string
    {
        return dirname(__DIR__, 2).'/resources/contract/v1';
    }
}
