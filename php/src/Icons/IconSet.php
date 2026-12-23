<?php

declare(strict_types=1);

namespace Halogen\Icons;

use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;
use Halogen\Schema\IconAlias;

/**
 * Icons of a package's or the host's own, with those of the panel's places that they take:
 *
 *     IconSet::make('shop-icons', resource_path('icons.json'))->icon(IconAlias::DashboardNavigationItem, new CustomIcon('shop-icons-mark'))
 */
final class IconSet
{
    // What a drawing may hold, so that no script, link or style reaches the browser through one.
    public const array ELEMENTS = ['circle', 'ellipse', 'line', 'path', 'polygon', 'polyline', 'rect'];

    public const array ATTRIBUTES = [
        'clip-rule', 'cx', 'cy', 'd', 'fill', 'fill-opacity', 'fill-rule', 'height', 'opacity', 'pathLength', 'points', 'r', 'rx',
        'ry', 'stroke', 'stroke-dasharray', 'stroke-dashoffset', 'stroke-linecap', 'stroke-linejoin', 'stroke-miterlimit',
        'stroke-opacity', 'stroke-width', 'transform', 'width', 'x', 'x1', 'x2', 'y', 'y1', 'y2',
    ];

    private const string KEBAB = '/^[a-z0-9]+(-[a-z0-9]+)*$/D';

    /** @internal What each problem says. */
    public const array RULES = [
        'id' => "the ID isn't in kebab case, or is one of Halogen's `halogen` and `halogen-*`.",
        'drawings' => 'the file is no JSON object of the drawings by their names.',
        'name' => "a drawing's name isn't in kebab case, or doesn't start with the set's ID and a hyphen.",
        'drawing' => 'a drawing is no list of SVG shapes with the attributes that a drawing may have.',
        'undrawn' => "an icon that the set gives a place isn't among its drawings.",
    ];

    /** @var array<mixed> The set's file as decoded: each icon's elements by its name. */
    public array $drawings {
        get => $this->drawings ??= $this->read();
    }

    /**
     * @internal
     *
     * @param  array<mixed>|null  $drawings
     * @param  array<string, string>  $icons  The icon that the set gives each alias, such as `custom:phosphor-house`.
     */
    public function __construct(public readonly string $id, ?array $drawings, public private(set) array $icons = [], private readonly string $path = '')
    {
        if ($drawings !== null) {
            $this->drawings = $drawings;
        }
    }

    /**
     * @param  string  $id  In kebab case, which each drawing's name starts with.
     * @param  string  $path  A JSON file of the drawings by their names, on a grid of 24 by 24, as lucide's `icon-nodes.json` has them.
     */
    public static function make(string $id, string $path): self
    {
        return new self($id, null, path: $path);
    }

    /** Shows the icon at a place of the panel's. One that the panel sets there itself wins. */
    public function icon(IconAlias $place, Icon|CustomIcon $icon): self
    {
        $this->icons[$place->value] = $icon instanceof Icon ? $icon->value : $icon->jsonSerialize();

        return $this;
    }

    /**
     * @internal
     *
     * @return array<string, Icon|CustomIcon>
     */
    public function shown(): array
    {
        return array_filter(array_map(IconDrawings::icon(...), $this->icons));
    }

    /**
     * @internal
     *
     * @return list<array{'circle'|'ellipse'|'line'|'path'|'polygon'|'polyline'|'rect', array<string, string>}>|null Null where the set has none, or one that a drawing may not hold.
     */
    public function drawing(string $name): ?array
    {
        if (! str_starts_with($name, "{$this->id}-")) {
            return null;
        }
        $drawing = $this->drawings[$name] ?? null;

        /** @var list<array{'circle'|'ellipse'|'line'|'path'|'polygon'|'polyline'|'rect', array<string, string>}>|null */
        return self::isDrawing($drawing) ? $drawing : null;
    }

    /** @return array<mixed> */
    private function read(): array
    {
        $drawings = json_decode(is_file($this->path) ? (string) file_get_contents($this->path) : '', true);

        // A list breaks the rule of the drawings.
        return is_array($drawings) ? $drawings : [null];
    }

    /** @return list<'id'|'drawings'|'name'|'drawing'|'undrawn'> The rules that the set breaks. */
    public function problems(): array
    {
        $isMap = $this->drawings === [] || ! array_is_list($this->drawings);
        $names = array_map(strval(...), array_keys($this->drawings));

        return array_keys(array_filter([
            'id' => ! $this->isId(),
            'drawings' => ! $isMap,
            'name' => $isMap && ! array_all($names, $this->isName(...)),
            'drawing' => $isMap && ! array_all($this->drawings, self::isDrawing(...)),
            'undrawn' => ! array_all($this->icons, fn (string $icon): bool => ! str_starts_with($icon, 'custom:') || $this->draws($icon)),
        ]));
    }

    public function covers(): bool
    {
        return $this->problems() === [] && $this->uncovered() === [];
    }

    /**
     * @internal
     *
     * @return list<IconAlias> The places that keep the renderer's own icon.
     */
    public function uncovered(): array
    {
        return array_values(array_filter(IconAlias::cases(), fn (IconAlias $alias): bool => ! $this->draws($this->icons[$alias->value] ?? '')));
    }

    private function draws(string $icon): bool
    {
        return str_starts_with($icon, 'custom:') && array_key_exists(substr($icon, strlen('custom:')), $this->drawings);
    }

    private function isId(): bool
    {
        return preg_match(self::KEBAB, $this->id) === 1 && $this->id !== 'halogen' && ! str_starts_with($this->id, 'halogen-');
    }

    private function isName(string $name): bool
    {
        return preg_match(self::KEBAB, $name) === 1 && str_starts_with($name, "{$this->id}-");
    }

    private static function isDrawing(mixed $drawing): bool
    {
        return is_array($drawing) && $drawing !== [] && array_is_list($drawing) && array_all($drawing, self::isElement(...));
    }

    private static function isElement(mixed $element): bool
    {
        return is_array($element)
            && array_is_list($element)
            && count($element) === 2
            && in_array($element[0], self::ELEMENTS, true)
            && is_array($element[1])
            && array_all($element[1], fn (mixed $value, int|string $name): bool => is_string($value) && in_array($name, self::ATTRIBUTES, true));
    }
}
