<?php

declare(strict_types=1);

namespace Halogen\Discussions;

use Halogen\Eloquent\Column;
use Halogen\Entries\Entry;
use Halogen\Entries\TextEntry;
use Halogen\Form\Field;
use Halogen\Form\RichEditor;
use Halogen\Http\RecordValues;
use Halogen\I18n\Translations;
use Halogen\I18n\Words;
use Halogen\Resource;
use Halogen\RichContent\RichContentRenderer;
use Halogen\Support\EnumLabels;
use Illuminate\Database\Eloquent\Model;

/**
 * The columns of a record that `discussionFields()` names, which all of its readers see.
 *
 * @internal
 */
final readonly class DiscussionFields
{
    public function __construct(private RecordValues $values) {}

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<string>|null Null where nobody asks the assistant in the resource's discussions.
     */
    public static function labels(Resource $resource): ?array
    {
        $columns = $resource->resolveAi()->discussionFields;

        return $columns === null ? null : array_map(fn (Column $column): string => self::label($resource, $column), $columns);
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @return list<array{string, string|null}> The label of each, and its text or null for a blank value.
     */
    public function of(Resource $resource, Model $record): array
    {
        $columns = $resource->resolveAi()->discussionFields ?? [];
        $names = array_map(fn (Column $column): string => $column->name(), $columns);
        $translated = array_values(array_filter($names, fn (string $name): bool => Translations::current()->translates($record, $name)));
        [$values] = $this->values->translated($record, $translated, $this->values->attributes($record, array_values(array_diff($names, $translated))));

        return array_map(function (Column $column) use ($resource, $values): array {
            $value = $values[$column->name()] ?? null;
            $text = trim(self::isHtml($resource, $column) ? self::textOfHtml($value) : self::text($value, EnumLabels::ofColumn($column) ?? []));

            return [self::label($resource, $column), $text === '' ? null : $text];
        }, $columns);
    }

    /**
     * What shows the column in the form and on the View page.
     *
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Column<Model, mixed>  $column
     * @return list<Field|Entry>
     */
    public static function shownBy(Resource $resource, Column $column): array
    {
        $form = $resource->resolveForm();

        return self::among([...$form->fields, ...$form->entries(), ...($resource->resolveInfolist()->entries ?? [])], $column);
    }

    /**
     * @param  list<Field|Entry>  $components
     * @param  Column<Model, mixed>  $column
     * @return list<Field|Entry>
     */
    public static function among(array $components, Column $column): array
    {
        return array_values(array_filter($components, fn (Field|Entry $component): bool => $component->column instanceof Column && $component->column->name() === $column->name()));
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Column<Model, mixed>  $column
     */
    private static function label(Resource $resource, Column $column): string
    {
        return (self::shownBy($resource, $column)[0] ?? null)?->resolvedLabel() ?? Words::column($column->name());
    }

    /**
     * @param  \Halogen\Resource<Model>  $resource
     * @param  Column<Model, mixed>  $column
     */
    private static function isHtml(Resource $resource, Column $column): bool
    {
        return array_any(self::shownBy($resource, $column), fn (Field|Entry $component): bool => $component instanceof RichEditor || $component instanceof TextEntry && $component->isHtml);
    }

    /** The words of rich text, without the addresses of its links and images. */
    private static function textOfHtml(mixed $value): string
    {
        /** @var array<string, mixed>|string $content */
        $content = is_array($value) || is_string($value) ? $value : '';
        $html = is_array($content) ? RichContentRenderer::make()->render($content, fn (): null => null) : $content;
        $lines = (string) preg_replace('~<br\s*/?>|</(?:p|h[1-6]|li|tr|blockquote|pre|summary|figcaption|div)>~i', "\n", $html);

        return (string) preg_replace('/\n{3,}/', "\n\n", html_entity_decode(strip_tags($lines), ENT_QUOTES | ENT_HTML5));
    }

    /** @param array<string> $labels Those of an enum's cases, by value. */
    private static function text(mixed $value, array $labels): string
    {
        return match (true) {
            is_bool($value) => $value ? 'true' : 'false',
            is_scalar($value) => $labels[(string) $value] ?? (string) $value,
            is_array($value) && array_is_list($value) => implode(', ', array_map(fn (mixed $one): string => self::text($one, $labels), $value)),
            $value === null => '',
            default => json_encode($value, JSON_THROW_ON_ERROR | JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_INVALID_UTF8_SUBSTITUTE),
        };
    }
}
