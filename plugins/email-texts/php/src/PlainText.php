<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Dom\Element;
use Dom\HTMLDocument;
use Dom\Node;
use Dom\Text;

/**
 * The body of an email for a reader whose mail client shows no HTML.
 *
 * @internal
 */
final class PlainText
{
    public static function of(string $html): string
    {
        $body = HTMLDocument::createFromString("<!DOCTYPE html><body>{$html}</body>", LIBXML_NOERROR, 'UTF-8')->body;
        $text = $body === null ? '' : self::within($body);

        return trim((string) preg_replace(['/\h*\n\h*/', '/\n{3,}/'], ["\n", "\n\n"], $text));
    }

    private static function within(Node $parent): string
    {
        $text = '';
        foreach ($parent->childNodes as $node) {
            $text .= match (true) {
                $node instanceof Text => (string) preg_replace('/\s+/u', ' ', $node->data),
                $node instanceof Element => self::element($node),
                default => '',
            };
        }

        return $text;
    }

    private static function element(Element $element): string
    {
        return match ($element->localName) {
            'br' => "\n",
            'hr' => "\n\n---\n\n",
            'a' => self::link(trim(self::within($element)), (string) $element->getAttribute('href')),
            'li' => '- '.trim(self::within($element))."\n",
            'style', 'script' => '',
            'p', 'h1', 'h2', 'h3', 'h4', 'h5', 'h6', 'div', 'ul', 'ol', 'blockquote', 'pre', 'table' => "\n\n".self::within($element)."\n\n",
            'tr' => self::within($element)."\n",
            'td', 'th' => self::within($element).' ',
            default => self::within($element),
        };
    }

    private static function link(string $text, string $url): string
    {
        return $url === '' || $text === $url ? $text : "{$text}: {$url}";
    }
}
