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

    /** @var array<string, mixed> */
    private static array $files = [];

    /** Whether the application has the package that reads a JSON Schema, which most tests of a panel do without. */
    public static function isInstalled(): bool
    {
        return class_exists(CompliantValidator::class);
    }

    /** @return list<string> */
    public static function page(HalogenPage $page, bool $isPartial = false): array
    {
        $props = clone $page->props;
        foreach ([...self::FRAMEWORK_PROPS, ...self::hostProps($page)] as $name) {
            unset($props->{$name});
        }
        $definition = self::definition($page);
        $problems = $isPartial
            ? self::partial($definition, $props)
            : self::problems("pages.schema.json#/\$defs/{$definition}", $props, 'props');

        return [...$problems, ...self::problems('flash.schema.json#/$defs/Flash', $page->flash, 'flash')];
    }

    /**
     * The props that Inertia lists as shared and the contract doesn't name. One that takes a name of the contract's is checked as Halogen's.
     *
     * @return list<string>
     */
    public static function hostProps(HalogenPage $page): array
    {
        $known = self::properties(self::parts('pages.schema.json', '/$defs/'.self::definition($page)));

        return array_values(array_filter($page->sharedProps, fn (string $name): bool => ! isset($known[$name]) && ! in_array($name, self::FRAMEWORK_PROPS, true)));
    }

    private static function definition(HalogenPage $page): string
    {
        return PageComponent::tryFrom($page->component) === null
            ? 'HostPageProps'
            : str_replace(['Halogen/', '/', 'OAuth'], ['', '', 'Oauth'], $page->component).'Props';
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
        $parts = self::parts('pages.schema.json', "/\$defs/{$definition}");
        $known = self::properties($parts);
        $patterns = array_merge([], ...array_map(fn (mixed $part): array => array_keys((array) data_get($part, 'patternProperties', [])), array_values($parts)));
        $problems = [];
        foreach ((array) $props as $name => $value) {
            if (isset($known[$name])) {
                $problems = [...$problems, ...self::problems($known[$name], $value, "props.{$name}")];
            } elseif (! array_any($patterns, fn (string $pattern): bool => preg_match("~{$pattern}~", (string) $name) === 1)) {
                $problems[] = "the contract refuses props.{$name}: the page has no such prop.";
            }
        }

        return $problems;
    }

    /**
     * @param  array<string, mixed>  $parts
     * @return array<string, string> Where each property of an object is.
     */
    private static function properties(array $parts): array
    {
        $found = [];
        foreach ($parts as $at => $part) {
            foreach (array_keys((array) data_get($part, 'properties', [])) as $name) {
                $found[(string) $name] = "{$at}/properties/{$name}";
            }
        }

        return $found;
    }

    /** @return array<string, mixed> An object and what it is composed of, by where each is. */
    private static function parts(string $file, string $pointer): array
    {
        self::$files[$file] ??= json_decode((string) file_get_contents(self::directory()."/{$file}"));
        $node = data_get(self::$files[$file], explode('/', ltrim($pointer, '/')));
        $parts = ["{$file}#{$pointer}" => $node];
        $ref = data_get($node, '$ref');
        if (is_string($ref)) {
            [$other, $at] = explode('#', $ref) + [1 => ''];
            $parts += self::parts($other === '' ? $file : basename($other), $at);
        }
        foreach (array_keys((array) data_get($node, 'allOf', [])) as $at) {
            $parts += self::parts($file, "{$pointer}/allOf/{$at}");
        }

        return $parts;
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
