<?php

declare(strict_types=1);

namespace Halogen\Icons;

use Halogen\Schema\IconAlias;

final readonly class IconSet
{
    // What a drawing may hold, so that no script, link or style reaches the browser through one.
    public const array ELEMENTS = ['circle', 'ellipse', 'line', 'path', 'polygon', 'polyline', 'rect'];

    public const array ATTRIBUTES = [
        'clip-rule', 'cx', 'cy', 'd', 'fill', 'fill-opacity', 'fill-rule', 'height', 'opacity', 'pathLength', 'points', 'r', 'rx',
        'ry', 'stroke', 'stroke-dasharray', 'stroke-dashoffset', 'stroke-linecap', 'stroke-linejoin', 'stroke-miterlimit',
        'stroke-opacity', 'stroke-width', 'transform', 'width', 'x', 'x1', 'x2', 'y', 'y1', 'y2',
    ];

    private const string KEBAB = '/^[a-z0-9]+(-[a-z0-9]+)*$/D';

    /**
     * @param  array<mixed>  $drawings  The set's file as decoded: each icon's elements by its name.
     * @param  array<string, string>  $icons  The icon that the set gives each alias, such as `custom:phosphor-house`.
     */
    public function __construct(
        public string $id,
        public array $drawings,
        public array $icons = [],
    ) {}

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
        return $this->problems() === []
            && array_all(IconAlias::cases(), fn (IconAlias $alias): bool => $this->draws($this->icons[$alias->value] ?? ''));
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
