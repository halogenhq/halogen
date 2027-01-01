<?php

declare(strict_types=1);

namespace Halogen\RichContent;

use Closure;

/**
 * A rich editor's content as TipTap's JSON document.
 *
 * @internal
 *
 * @phpstan-type Node array<array-key, mixed>
 */
final readonly class ContentDocument
{
    public const int MOST_COLUMNS = 12;

    private const int MAX_DEPTH = 100;

    private const array PLAIN_NODES = [
        'doc', 'blockquote', 'bulletList', 'listItem', 'codeBlock', 'horizontalRule', 'hardBreak', 'lead', 'details',
        'detailsSummary', 'detailsContent', 'table', 'tableRow', 'gridColumn',
        'figure', 'figcaption',
    ];

    private const array ALIGNMENTS = ['start', 'center', 'end', 'justify'];

    private const array PLAIN_MARKS = [
        'bold' => 'strong', 'italic' => 'em', 'underline' => 'u', 'strike' => 's', 'code' => 'code',
        'subscript' => 'sub', 'superscript' => 'sup', 'highlight' => 'mark', 'small' => 'small',
    ];

    public function __construct(private ContentRules $rules) {}

    /**
     * What the rules keep of the document. A value that is none becomes an empty one.
     *
     * @return Node
     */
    public function sanitize(mixed $document): array
    {
        $kept = is_array($document) && ($document['type'] ?? null) === 'doc' ? $this->node($document, 0) : null;

        return ($kept ?? ['type' => 'doc']) + ['content' => []];
    }

    public static function isBlank(mixed $node): bool
    {
        if (! is_array($node)) {
            return true;
        }

        return match ($node['type'] ?? null) {
            'text' => ! is_string($node['text'] ?? null) || preg_match('/^[\s\x{00A0}]*$/u', $node['text']) === 1,
            'image', 'horizontalRule', 'customBlock', 'mention', 'mergeTag' => false,
            default => array_all(self::children($node), self::isBlank(...)),
        };
    }

    /**
     * The characters of a clean document's text, as `conformance/vectors/rich-text-lengths.json` counts them. A mention
     * and a merge tag count as the editor shows them, `@Ann` and `{{ first_name }}`.
     *
     * @param  Node  $node
     */
    public static function length(array $node): int
    {
        $attributes = is_array($node['attrs'] ?? null) ? $node['attrs'] : [];
        $characters = fn (mixed $text): int => is_string($text) ? mb_strlen($text) : 0;

        return match ($node['type'] ?? null) {
            'text' => $characters($node['text'] ?? null),
            'mention' => 1 + $characters($attributes['label'] ?? $attributes['id'] ?? null),
            'mergeTag' => 6 + $characters($attributes['id'] ?? null),
            default => array_sum(array_map(self::length(...), self::children($node))),
        };
    }

    /** @return list<string> What each image names as its file: an upload's token, or a path. */
    public static function attachments(mixed $node): array
    {
        if (! is_array($node)) {
            return [];
        }
        $attributes = $node['attrs'] ?? null;
        $own = ($node['type'] ?? null) === 'image' && is_array($attributes) && is_string($attributes['id'] ?? null) ? [$attributes['id']] : [];

        return array_values(array_unique(array_merge($own, ...array_map(self::attachments(...), self::children($node)))));
    }

    /**
     * Gives each attached image another file and URL.
     *
     * @param  Node  $node
     * @param  Closure(string, string|null): (array{string, string|null}|null)  $file  Takes the file and the URL that the image has. Null takes the image away, with the figure around it.
     * @return Node|null
     */
    public static function attach(array $node, Closure $file): ?array
    {
        $attributes = $node['attrs'] ?? null;
        if (($node['type'] ?? null) === 'image' && is_array($attributes) && is_string($attributes['id'] ?? null)) {
            $given = $file($attributes['id'], is_string($attributes['src'] ?? null) ? $attributes['src'] : null);
            if ($given === null) {
                return null;
            }
            unset($attributes['src']);
            $node['attrs'] = ['id' => $given[0], ...($given[1] === null ? [] : ['src' => $given[1]])] + $attributes;
        }
        if (isset($node['content'])) {
            $children = self::children($node);
            $kept = array_map(fn (array $child): ?array => self::attach($child, $file), $children);
            if (($node['type'] ?? null) === 'figure' && array_any($children, fn (array $child, int $index): bool => ($child['type'] ?? null) === 'image' && $kept[$index] === null)) {
                return null;
            }
            $node['content'] = array_values(array_filter($kept, is_array(...)));
        }

        return $node;
    }

    /**
     * The document as the editor writes it in HTML.
     *
     * @param  Node  $node  A sanitized one.
     * @param  list<TextColor>  $colors
     */
    public static function toHtml(array $node, array $colors): string
    {
        $attributes = is_array($node['attrs'] ?? null) ? $node['attrs'] : [];
        $text = fn (string $name, string $default = ''): string => is_scalar($attributes[$name] ?? null) ? (string) $attributes[$name] : $default;
        /** @var Closure(string ...): array<string, string> $given */
        $given = fn (string ...$names): array => array_map(strval(...), array_filter(array_intersect_key($attributes, array_flip($names)), is_scalar(...)));
        $inside = implode('', array_map(fn (array $child): string => self::toHtml($child, $colors), self::children($node)));
        $align = isset($attributes['textAlign']) ? ['style' => "text-align: {$text('textAlign')}"] : [];

        return match ($node['type'] ?? null) {
            'text' => self::marked($node, $colors),
            'paragraph' => self::wrap($inside, 'p', $align),
            'heading' => self::wrap($inside, "h{$text('level', '1')}", $align),
            'blockquote' => self::wrap($inside, 'blockquote'),
            'bulletList' => self::wrap($inside, 'ul'),
            'orderedList' => self::wrap($inside, 'ol', $text('start', '1') === '1' ? [] : $given('start')),
            'listItem' => self::wrap($inside, 'li'),
            'codeBlock' => "<pre><code>{$inside}</code></pre>",
            'horizontalRule' => '<hr>',
            'hardBreak' => '<br>',
            'image' => ContentHtml::open('img', [...$given('src'), ...$given('alt'), ...$given('title'), ...(isset($attributes['id']) ? ['data-id' => $text('id')] : []), ...$given('width'), ...$given('height')]),
            'lead' => self::wrap($inside, 'div', ['class' => 'lead']),
            'details' => self::wrap($inside, 'details'),
            'detailsSummary' => self::wrap($inside, 'summary'),
            'figure', 'figcaption' => self::wrap($inside, (string) $node['type']),
            'detailsContent', 'gridColumn' => self::wrap($inside, 'div', ['data-type' => (string) $node['type']]),
            'table' => "<table><tbody>{$inside}</tbody></table>",
            'tableRow' => self::wrap($inside, 'tr'),
            'tableCell' => self::wrap($inside, 'td', $given('colspan', 'rowspan')),
            'tableHeader' => self::wrap($inside, 'th', $given('colspan', 'rowspan')),
            'grid' => self::wrap($inside, 'div', ['data-type' => 'grid', 'data-cols' => $text('cols', '2')]),
            'customBlock' => ContentHtml::open('div', ['data-type' => 'customBlock', 'data-id' => $text('id'), 'data-config' => json_encode($attributes['config'] ?? null, JSON_THROW_ON_ERROR)]).'</div>',
            'mention' => ContentHtml::open('span', ['data-type' => 'mention', 'data-id' => $text('id'), 'data-label' => $text('label'), 'data-mention-suggestion-char' => '@']).ContentHtml::text("@{$text('label')}").'</span>',
            'mergeTag' => ContentHtml::open('span', ['data-type' => 'mergeTag', 'data-id' => $text('id')]).ContentHtml::text("{{ {$text('id')} }}").'</span>',
            default => $inside,
        };
    }

    /** @param array<string, string> $attributes */
    private static function wrap(string $inside, string $element, array $attributes = []): string
    {
        return ContentHtml::open($element, $attributes)."{$inside}</{$element}>";
    }

    /**
     * @param  Node  $node
     * @return Node|null
     */
    private function node(array $node, int $depth): ?array
    {
        $type = $node['type'] ?? null;
        if ($depth > self::MAX_DEPTH || ! is_string($type)) {
            return null;
        }
        $given = is_array($node['attrs'] ?? null) ? $node['attrs'] : [];
        $kept = ['type' => $type];
        $attributes = [];
        switch ($type) {
            case 'text':
                if (! is_string($node['text'] ?? null) || $node['text'] === '') {
                    return null;
                }
                $marks = array_values(array_filter(array_map($this->mark(...), is_array($node['marks'] ?? null) ? $node['marks'] : [])));

                return [...$kept, 'text' => $node['text'], ...($marks === [] ? [] : ['marks' => $marks])];
            case 'paragraph':
            case 'heading':
                $attributes = [
                    ...(in_array($given['textAlign'] ?? null, self::ALIGNMENTS, true) ? ['textAlign' => $given['textAlign']] : []),
                    ...($type === 'heading' ? self::whole($given, ['level'], 1, 6) : []),
                ];
                break;
            case 'orderedList':
                $attributes = self::whole($given, ['start'], 0);
                break;
            case 'image':
                $attributes = [
                    ...array_filter(array_intersect_key($given, ['alt' => true, 'title' => true, 'id' => true]), is_string(...)),
                    ...self::whole($given, ['width', 'height'], 0),
                    ...(is_string($given['src'] ?? null) && (new ContentRules)->isLink($given['src']) ? ['src' => $given['src']] : []),
                ];
                break;
            case 'tableCell':
            case 'tableHeader':
                $widths = $given['colwidth'] ?? null;
                $attributes = [
                    ...self::whole($given, ['colspan', 'rowspan'], 1, 65535),
                    ...(is_array($widths) && array_is_list($widths) && array_all($widths, fn (mixed $width): bool => is_int($width) && $width >= 0) ? ['colwidth' => $widths] : []),
                ];
                break;
            case 'grid':
                $attributes = self::whole($given, ['cols'], 1, self::MOST_COLUMNS);
                break;
            case 'customBlock':
                $id = is_string($given['id'] ?? null) ? $given['id'] : '';
                $block = $this->rules->block($id, $given['config'] ?? null);
                if ($block === null) {
                    return null;
                }

                return [...$kept, 'attrs' => ['id' => $id, 'config' => (object) $block->config()]];
            case 'mention':
                if (! $this->rules->hasMentions || ! is_string($given['id'] ?? null) && ! is_int($given['id'] ?? null)) {
                    return null;
                }

                return [...$kept, 'attrs' => [
                    'id' => (string) $given['id'],
                    ...(is_string($given['label'] ?? null) ? ['label' => $given['label']] : []),
                    ...(($given['mentionSuggestionChar'] ?? null) === '@' ? ['mentionSuggestionChar' => '@'] : []),
                ]];
            case 'mergeTag':
                return is_string($given['id'] ?? null) && $this->rules->isMergeTag($given['id']) ? [...$kept, 'attrs' => ['id' => $given['id']]] : null;
            default:
                $extension = array_find($this->rules->extensions, fn (RichContentExtension $one): bool => isset($one->nodes[$type]));
                if ($extension === null && ! in_array($type, self::PLAIN_NODES, true)) {
                    return null;
                }
                $attributes = $extension === null ? [] : self::scalars($given, $extension->nodes[$type]);
        }
        $children = array_values(array_filter(array_map(fn (array $child): ?array => $this->node($child, $depth + 1), self::children($node))));

        return [
            ...$kept,
            ...($attributes === [] ? [] : ['attrs' => $attributes]),
            ...($children === [] ? [] : ['content' => $children]),
        ];
    }

    /** @return Node|null */
    private function mark(mixed $mark): ?array
    {
        $type = is_array($mark) ? $mark['type'] ?? null : null;
        if (! is_array($mark) || ! is_string($type)) {
            return null;
        }
        if (isset(self::PLAIN_MARKS[$type])) {
            return ['type' => $type];
        }
        $given = is_array($mark['attrs'] ?? null) ? $mark['attrs'] : [];
        if ($type === 'link') {
            return is_string($given['href'] ?? null) && $this->rules->isLink($given['href'])
                ? ['type' => 'link', 'attrs' => ['href' => $given['href'], ...(($given['target'] ?? null) === '_blank' ? ['target' => '_blank'] : [])]]
                : null;
        }
        if ($type === 'textColor') {
            return in_array($given['data-color'] ?? null, $this->rules->colors, true) ? ['type' => 'textColor', 'attrs' => ['data-color' => $given['data-color']]] : null;
        }
        $extension = array_find($this->rules->extensions, fn (RichContentExtension $one): bool => isset($one->marks[$type]));
        if ($extension === null) {
            return null;
        }
        $attributes = self::scalars($given, $extension->marks[$type]);

        return ['type' => $type, ...($attributes === [] ? [] : ['attrs' => $attributes])];
    }

    /**
     * @param  Node  $node
     * @param  list<TextColor>  $colors
     */
    private static function marked(array $node, array $colors): string
    {
        $html = ContentHtml::text(is_string($node['text'] ?? null) ? $node['text'] : '');
        foreach (array_reverse(is_array($node['marks'] ?? null) ? $node['marks'] : []) as $mark) {
            $type = is_array($mark) && is_string($mark['type'] ?? null) ? $mark['type'] : '';
            $attributes = is_array($mark) && is_array($mark['attrs'] ?? null) ? array_map(strval(...), array_filter($mark['attrs'], is_scalar(...))) : [];
            $color = $type === 'textColor' ? array_find($colors, fn (TextColor $color): bool => $color->name === ($attributes['data-color'] ?? null)) : null;
            [$element, $written] = match (true) {
                $type === 'link' && isset($attributes['href']) => ['a', array_intersect_key($attributes, ['href' => true, 'target' => true])],
                $color !== null => ['span', ['data-color' => $color->name, 'style' => "color: {$color->css()}"]],
                default => [self::PLAIN_MARKS[$type] ?? null, []],
            };
            $html = $element === null ? $html : ContentHtml::open($element, $written).$html."</{$element}>";
        }

        return $html;
    }

    /**
     * @param  Node  $given
     * @param  list<string>  $names
     * @return array<string, int>
     */
    private static function whole(array $given, array $names, int $least, int $most = PHP_INT_MAX): array
    {
        return array_filter(array_intersect_key($given, array_flip($names)), fn (mixed $value): bool => is_int($value) && $value >= $least && $value <= $most);
    }

    /**
     * @param  Node  $given
     * @param  list<string>  $names
     * @return array<string, bool|float|int|string>
     */
    private static function scalars(array $given, array $names): array
    {
        return array_filter(array_intersect_key($given, array_flip($names)), is_scalar(...));
    }

    /**
     * @param  Node  $node
     * @return list<Node>
     */
    private static function children(array $node): array
    {
        return array_values(array_filter(is_array($node['content'] ?? null) ? $node['content'] : [], is_array(...)));
    }
}
