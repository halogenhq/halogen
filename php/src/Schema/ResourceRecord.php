<?php

declare(strict_types=1);

namespace Halogen\Schema;

use JsonSerializable;

/** @internal */
final readonly class ResourceRecord implements JsonSerializable
{
    /**
     * @param  array<string, mixed>  $attributes
     * @param  Map<CellState>|Absent  $cells
     * @param  Map<string>|Absent  $currencies
     * @param  Map<EntryState>|Absent  $entries
     * @param  Map<string>|Absent  $html
     * @param  Map<string>|Absent  $locales
     * @param  Map<int|float|string>|Absent  $maxValues
     * @param  Map<string>|Absent  $peeks
     */
    public function __construct(
        public array $attributes,
        public string|Absent $title = Absent::Property,
        public Map|Absent $cells = Absent::Property,
        public Map|Absent $currencies = Absent::Property,
        public Map|Absent $html = Absent::Property,
        public Map|Absent $locales = Absent::Property,
        public Map|Absent $maxValues = Absent::Property,
        public Map|Absent $peeks = Absent::Property,
        public Color|CustomColor|Absent $color = Absent::Property,
        public Color|CustomColor|Absent $layoutColor = Absent::Property,
        public string|Absent $version = Absent::Property,
        public Map|Absent $entries = Absent::Property,
    ) {}

    public function jsonSerialize(): object
    {
        $added = [
            '$title' => $this->title,
            '$cells' => $this->cells,
            '$currencies' => $this->currencies,
            '$entries' => $this->entries,
            '$html' => $this->html,
            '$locales' => $this->locales,
            '$maxValues' => $this->maxValues,
            '$peeks' => $this->peeks,
            '$color' => $this->color,
            '$layoutColor' => $this->layoutColor,
            '$version' => $this->version,
        ];

        return (object) ($this->attributes + array_filter($added, fn (mixed $value): bool => $value !== Absent::Property));
    }
}
