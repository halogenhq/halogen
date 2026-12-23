<?php

declare(strict_types=1);

namespace Halogen\I18n;

use Closure;
use Halogen\Entries\Entry;
use Halogen\Entries\TextEntry;
use Halogen\Form\Field;
use Halogen\PanelDefinition;
use Halogen\Table\Column;
use Halogen\Table\Filter;
use Halogen\Table\TextColumn;
use Halogen\Table\UntranslatedFilter;
use Illuminate\Contracts\Container\Container;
use Illuminate\Database\Eloquent\Model;
use Throwable;

/**
 * What the boot check says of a panel's languages and of what its resources translate.
 *
 * @internal
 */
final readonly class TranslationProblems
{
    public function __construct(private PanelDefinition $panel, private Container $container) {}

    /**
     * @param  array<\Halogen\Resource<Model>>  $resources
     * @return list<string>
     */
    public function problems(array $resources): array
    {
        $settings = $this->panel->languages;
        /** @var TranslationDriver|null $driver */
        $driver = $settings->driver === null || ! is_a($settings->driver, TranslationDriver::class, true) ? null : $this->container->make($settings->driver);
        $problems = $settings->driver !== null && $driver === null ? ["translationDriver(): {$settings->driver} doesn't implement ".TranslationDriver::class.'.'] : [];
        foreach ($resources as $resource) {
            foreach (self::translated($resource) as $at => [$name, $needed]) {
                $at = $resource::class."::{$at} [{$name}]";
                $problems = [...$problems, ...array_keys(array_filter([
                    "{$at} is translated, and the panel names no language of its records. Add `contentLocale('en', 'English')`." => $settings->content === [],
                    "{$at} is translated, and nothing reads its values. Add `translationDriver()` to the panel." => $settings->driver === null,
                    "{$at} is translated, and ".class_basename((string) $settings->driver).' doesn\'t know the column.' => $driver !== null && ! $driver->isTranslatable(new ($resource->model()), $name),
                ]))];
                foreach ($settings->content === [] ? [] : array_diff($needed, array_keys($settings->content)) as $locale) {
                    $problems[] = "{$at} requires the language [{$locale}], which isn't one of the panel's. Add it with `contentLocale()`.";
                }
            }
        }

        return $problems;
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return iterable<string, array{string, list<string>}>
     */
    private static function translated(\Halogen\Resource $resource): iterable
    {
        foreach (self::of(fn (): array => $resource->resolveForm()->fields) as $field) {
            if ($field instanceof Field && $field->isTranslatable()) {
                yield 'form()' => [$field->name(), $field->neededLocales()];
            }
        }
        foreach (self::of(fn (): array => [...$resource->resolveTable()->columns, ...$resource->resolveTable()->filters]) as $item) {
            if ($item instanceof TextColumn && $item->isTranslatable || $item instanceof UntranslatedFilter) {
                yield 'table()' => [(string) $item->column?->name(), []];
            }
        }
        foreach (self::of(fn (): array => $resource->resolveInfolist()->entries ?? []) as $entry) {
            if ($entry instanceof TextEntry && $entry->isTranslatable) {
                yield 'infolist()' => [$entry->name(), []];
            }
        }
    }

    /**
     * A builder that throws has a problem of its own.
     *
     * @param  Closure(): array<Field|Column|Filter|Entry>  $items
     * @return array<Field|Column|Filter|Entry>
     */
    private static function of(Closure $items): array
    {
        try {
            return $items();
        } catch (Throwable) {
            return [];
        }
    }
}
