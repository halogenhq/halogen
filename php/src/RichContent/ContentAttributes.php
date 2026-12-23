<?php

declare(strict_types=1);

namespace Halogen\RichContent;

use Symfony\Component\HtmlSanitizer\HtmlSanitizerConfig;
use Symfony\Component\HtmlSanitizer\Visitor\AttributeSanitizer\AttributeSanitizerInterface;

/**
 * The values that an attribute of a rich editor's content takes.
 *
 * @internal
 */
final readonly class ContentAttributes implements AttributeSanitizerInterface
{
    private const array STYLES = ['text-align', 'color', 'width', 'min-width'];

    /** @var array<string, array<string, list<string>>> The only values of an attribute, by element. */
    private array $values;

    public function __construct(ContentRules $rules)
    {
        $this->values = [
            'a' => ['target' => ['_blank']],
            'div' => [
                'data-type' => ['detailsContent', 'grid', 'gridColumn', ...($rules->blocks === [] ? [] : ['customBlock'])],
                'data-cols' => array_map(strval(...), range(1, ContentDocument::MOST_COLUMNS)),
            ],
            'span' => [
                'data-type' => [...($rules->hasMentions ? ['mention'] : []), ...($rules->hasMergeTags() ? ['mergeTag'] : [])],
                'data-mention-suggestion-char' => $rules->hasMentions ? ['@'] : [],
                'data-color' => $rules->colors,
            ],
        ];
    }

    public function getSupportedElements(): ?array
    {
        return null;
    }

    public function getSupportedAttributes(): array
    {
        return ['class', 'style', 'target', 'data-type', 'data-cols', 'data-mention-suggestion-char', 'data-color'];
    }

    public function sanitizeAttribute(string $element, string $attribute, string $value, HtmlSanitizerConfig $config): ?string
    {
        if ($attribute === 'style') {
            return self::style($value);
        }
        if ($element === 'div' && $attribute === 'class') {
            return in_array('lead', preg_split('/\s+/', $value) ?: [], true) ? 'lead' : null;
        }
        $values = $this->values[$element][$attribute] ?? null;

        return $values === null || in_array($value, $values, true) ? $value : null;
    }

    private static function style(string $style): ?string
    {
        $kept = [];
        foreach (explode(';', $style) as $declaration) {
            [$name, $value] = array_map(trim(...), [...explode(':', $declaration, 2), '']);
            $name = strtolower($name);
            // A comment or an escape could hide a function that loads something.
            if (in_array($name, self::STYLES, true) && $value !== '' && preg_match('~[\\\\<>]|/\*|url\s*\(|expression~i', $value) !== 1) {
                $kept[] = "{$name}:{$value}";
            }
        }

        return $kept === [] ? null : implode(';', $kept);
    }
}
