<?php

declare(strict_types=1);

namespace Halogen\RichContent;

use Closure;
use Dom\Element;
use Dom\HTMLDocument;
use Illuminate\Contracts\Support\Htmlable;
use Symfony\Component\HtmlSanitizer\HtmlSanitizer;
use Symfony\Component\HtmlSanitizer\HtmlSanitizerAction;
use Symfony\Component\HtmlSanitizer\HtmlSanitizerConfig;

/**
 * A rich editor's content in HTML.
 *
 * @internal
 */
final class ContentHtml
{
    private const array PLAIN = [
        'br', 'strong', 'em', 'u', 's', 'sub', 'sup', 'code', 'mark', 'small', 'pre', 'blockquote', 'ul', 'li', 'hr',
        'details', 'summary', 'figure', 'figcaption', 'colgroup', 'thead', 'tbody', 'tr',
    ];

    private const array STYLED = ['p', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'table', 'col'];

    // A page that the link opens has no access to this one.
    private const string REL = 'noopener noreferrer';

    private ?HtmlSanitizer $sanitizer = null;

    public function __construct(private readonly ContentRules $rules) {}

    /** What the rules keep of the content, written as the editor writes it. */
    public function sanitize(string $html): string
    {
        $this->sanitizer ??= new HtmlSanitizer($this->config());
        $document = self::parse($this->sanitizer->sanitize($html));
        foreach (self::elements($document, 'div, span') as $element) {
            $this->settle($element);
        }

        return self::write($document);
    }

    public static function isBlank(string $html): bool
    {
        $document = self::parse($html);

        return preg_match('/^[\s\x{00A0}]*$/u', (string) $document->body?->textContent) === 1
            && self::elements($document, 'img, hr, div[data-type="customBlock"]') === [];
    }

    /** The characters of its text, as `conformance/vectors/rich-text-lengths.json` counts them. */
    public static function length(string $html): int
    {
        return mb_strlen((string) self::parse($html)->body?->textContent);
    }

    /** @return list<string> What each image names as its file: an upload's token, or a path. */
    public static function attachments(string $html): array
    {
        if (! str_contains($html, 'data-id')) {
            return [];
        }

        return array_values(array_unique(array_map(fn (Element $image): string => (string) $image->getAttribute('data-id'), self::elements(self::parse($html), 'img[data-id]'))));
    }

    /**
     * Gives each attached image another file and URL.
     *
     * @param  Closure(string, string|null): (array{string, string|null}|null)  $file  Takes the file and the URL that the image has. Null takes the image away, with the figure around it.
     */
    public static function attach(string $html, Closure $file): string
    {
        if (! str_contains($html, 'data-id')) {
            return $html;
        }
        $document = self::parse($html);
        foreach (self::elements($document, 'img[data-id]') as $image) {
            // It went with the figure of another.
            if (! $image->isConnected) {
                continue;
            }
            $given = $file((string) $image->getAttribute('data-id'), $image->getAttribute('src'));
            if ($given === null) {
                ($image->closest('figure') ?? $image)->remove();

                continue;
            }
            [$path, $url] = $given;
            self::set($image, $url === null ? ['data-id' => $path] : ['src' => $url, 'data-id' => $path], ['src', 'data-id']);
        }

        return self::write($document);
    }

    /**
     * Puts HTML that the application trusts in the place of each block, and the value of each merge tag in its own.
     *
     * @param  Closure(CustomBlock): string  $render
     * @param  Closure(string): (string|Htmlable|null)  $value  Text, or trusted HTML. Null leaves the tag's name.
     */
    public function replace(string $html, Closure $render, Closure $value): string
    {
        $document = self::parse($html);
        $rendered = [];
        foreach (self::elements($document, 'div[data-type="customBlock"], span[data-type="mergeTag"]') as $node) {
            $id = (string) $node->getAttribute('data-id');
            if ($node->localName === 'span') {
                $given = $value($id) ?? "{{ {$id} }}";
                if (is_string($given)) {
                    $node->replaceWith($given);

                    continue;
                }
                $trusted = $given->toHtml();
            } else {
                $block = $this->rules->block($id, json_decode((string) $node->getAttribute('data-config'), true));
                $trusted = $block === null ? '' : $render($block);
            }
            // Trusted HTML goes in as it is, once the rest is written.
            do {
                $place = 'halogen'.bin2hex(random_bytes(16));
            } while (str_contains($html, $place));
            $rendered[$place] = $trusted;
            $node->replaceWith($place);
        }

        return strtr(self::write($document), $rendered);
    }

    /** @param array<string, string> $attributes */
    public static function open(string $element, array $attributes = []): string
    {
        $written = array_map(fn (string $name, string $value): string => ' '.$name.'="'.strtr($value, ['&' => '&amp;', "\u{A0}" => '&nbsp;', '"' => '&quot;']).'"', array_keys($attributes), $attributes);

        return "<{$element}".implode('', $written).'>';
    }

    public static function text(string $text): string
    {
        return strtr($text, ['&' => '&amp;', "\u{A0}" => '&nbsp;', '<' => '&lt;', '>' => '&gt;']);
    }

    private function config(): HtmlSanitizerConfig
    {
        $config = (new HtmlSanitizerConfig)
            // An element of no use to the editor leaves its text.
            ->defaultAction(HtmlSanitizerAction::Block)
            ->withMaxInputLength(-1)
            ->allowLinkSchemes(['http', 'https', 'mailto', 'tel', ...$this->rules->schemes])
            ->allowRelativeLinks()
            ->allowMediaSchemes(['http', 'https'])
            ->allowRelativeMedias()
            ->withAttributeSanitizer(new ContentAttributes($this->rules));
        foreach (self::PLAIN as $element) {
            $config = $config->allowElement($element);
        }
        foreach (self::STYLED as $element) {
            $config = $config->allowElement($element, ['style']);
        }
        foreach ($this->rules->extensions as $extension) {
            foreach ($extension->elements as $element => $attributes) {
                $config = $config->allowElement($element, [...array_keys($config->getAllowedElements()[$element] ?? []), ...$attributes]);
            }
        }
        $own = [
            'a' => ['href', 'target'],
            'img' => ['src', 'alt', 'title', 'data-id', 'width', 'height'],
            'ol' => ['start'],
            'th' => ['colspan', 'rowspan', 'colwidth'],
            'td' => ['colspan', 'rowspan', 'colwidth'],
            'div' => ['class', 'data-type', 'data-cols', 'data-id', 'data-config', 'data-label'],
            'span' => ['style', 'data-type', 'data-color', 'data-mention-suggestion-char', 'data-id', 'data-config', 'data-label'],
        ];
        foreach ($own as $element => $attributes) {
            $config = $config->allowElement($element, [...array_keys($config->getAllowedElements()[$element] ?? []), ...$attributes]);
        }

        return $config->forceAttribute('a', 'rel', self::REL)
            ->dropElement('script')->dropElement('style');
    }

    /** Checks the data of a block, a mention and a merge tag, which only the rules can tell. */
    private function settle(Element $element): void
    {
        $type = $element->getAttribute('data-type');
        $id = $element->getAttribute('data-id');
        $label = $element->getAttribute('data-label');
        $config = $element->getAttribute('data-config');
        $node = $type === null ? [] : ['data-type' => $type];
        if ($element->localName === 'div') {
            if ($type === 'customBlock') {
                $block = $this->rules->block((string) $id, json_decode((string) $config, true));
                if ($block === null) {
                    $element->remove();

                    return;
                }
                $node += ['data-id' => (string) $id, 'data-config' => self::json($block)];
            } elseif ($type === null && $config !== null) {
                $element->remove();

                return;
            }
        } elseif ($type === 'mention') {
            $node = $id === null || $label === null ? [] : [...$node, 'data-id' => $id, 'data-label' => $label];
        } elseif ($type === 'mergeTag') {
            $node = $this->rules->isMergeTag((string) $id) ? [...$node, 'data-id' => (string) $id] : [];
        }
        if ($node === []) {
            $element->removeAttribute('data-mention-suggestion-char');
        }
        self::set($element, $node, ['data-type', 'data-id', 'data-config', 'data-label']);
    }

    public static function json(CustomBlock $block): string
    {
        return json_encode((object) $block->config(), JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
    }

    /**
     * Writes the attributes ahead of the element's others, as the editor does.
     *
     * @param  array<string, string>  $attributes
     * @param  list<string>  $taken  Those that go otherwise.
     */
    private static function set(Element $element, array $attributes, array $taken): void
    {
        foreach (iterator_to_array($element->attributes) as $attribute) {
            if (! in_array($attribute->name, $taken, true)) {
                $attributes[$attribute->name] = $attribute->value;
            }
            $element->removeAttribute($attribute->name);
        }
        foreach ($attributes as $name => $value) {
            $element->setAttribute($name, $value);
        }
    }

    private static function parse(string $html): HTMLDocument
    {
        return HTMLDocument::createFromString("<!DOCTYPE html><body>{$html}</body>", LIBXML_NOERROR, 'UTF-8');
    }

    private static function write(HTMLDocument $document): string
    {
        return (string) $document->body?->innerHTML;
    }

    /** @return list<Element> */
    private static function elements(HTMLDocument $document, string $selector): array
    {
        return array_values(iterator_to_array($document->querySelectorAll($selector)));
    }
}
