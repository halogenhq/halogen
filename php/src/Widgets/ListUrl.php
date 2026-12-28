<?php

declare(strict_types=1);

namespace Halogen\Widgets;

use BackedEnum;
use Halogen\Eloquent\Column;
use Halogen\Http\ResourceAccess;
use Halogen\PanelResources;
use Halogen\Resource;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use Stringable;

/**
 * The URL of a resource's list, with the tab and the filters that it opens with.
 *
 * @template TModel of Model
 */
final class ListUrl implements Stringable
{
    private ?string $tab = null;

    /** @var array<string, string|list<string>> */
    private array $filters = [];

    /** @param class-string<\Halogen\Resource<TModel>> $resource */
    private function __construct(private readonly string $resource) {}

    /**
     * @template TOf of Model
     *
     * @param  class-string<\Halogen\Resource<TOf>>  $resource
     * @return self<TOf>
     */
    public static function to(string $resource): self
    {
        return new self($resource);
    }

    /** @return $this */
    public function tab(string $name): self
    {
        $this->tab = $name;

        return $this;
    }

    /**
     * @param  Column<TModel, mixed>|string  $filter  The filter's column, or its name.
     * @param  string|int|bool|BackedEnum|list<string|int|BackedEnum>  $value
     * @return $this
     */
    public function filter(Column|string $filter, string|int|bool|BackedEnum|array $value): self
    {
        $this->filters[$filter instanceof Column ? $filter->name() : $filter] = self::text($value);

        return $this;
    }

    public function __toString(): string
    {
        $resources = app(PanelResources::class);
        $url = $resources->url($resources->get($this->resource), 'index', isAbsolute: true);
        $query = Arr::query(array_filter(['tab' => $this->tab, 'filter' => $this->filters], fn (string|array|null $part): bool => $part !== null && $part !== []));

        return $query === '' ? $url : "{$url}?{$query}";
    }

    /**
     * @internal
     *
     * @param  list<self<*>|null>  $urls
     * @return list<string|null>|null Those that lead to a list that the user may open, or null for none.
     */
    public static function shown(array $urls): ?array
    {
        $isOpen = [];

        foreach ($urls as $url) {
            if ($url !== null) {
                $isOpen[$url->resource] ??= $url->isOpen();
            }
        }

        return in_array(true, $isOpen, true) ? array_map(fn (?self $url): ?string => $url !== null && $isOpen[$url->resource] ? (string) $url : null, $urls) : null;
    }

    private function isOpen(): bool
    {
        $resource = app(PanelResources::class)->all()[$this->resource] ?? null;

        return $resource !== null && $resource->hasPages() && $resource->parentResource() === null && app(ResourceAccess::class)->shares($resource);
    }

    /**
     * @internal As the query string has it.
     *
     * @param  string|int|bool|BackedEnum|list<string|int|BackedEnum>  $value
     * @return string|list<string>
     */
    public static function text(string|int|bool|BackedEnum|array $value): string|array
    {
        $one = fn (string|int|bool|BackedEnum $value): string => match (true) {
            is_bool($value) => var_export($value, true),
            $value instanceof BackedEnum => (string) $value->value,
            default => (string) $value,
        };

        return is_array($value) ? array_map($one, $value) : $one($value);
    }
}
