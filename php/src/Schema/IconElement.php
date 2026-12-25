<?php

declare(strict_types=1);

namespace Halogen\Schema;

use JsonSerializable;

/** @internal */
final readonly class IconElement implements JsonSerializable
{
    /**
     * @param  'circle'|'ellipse'|'line'|'path'|'polygon'|'polyline'|'rect'  $tag
     * @param  Map<string>  $attributes
     */
    public function __construct(
        public string $tag,
        public Map $attributes,
    ) {}

    /** @return array{string, Map<string>} */
    public function jsonSerialize(): array
    {
        return [$this->tag, $this->attributes];
    }
}
